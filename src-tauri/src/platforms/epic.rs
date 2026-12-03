//! Epic Games.
//! - installed games: %ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item (JSON)
//! - owned games (installed or not): Data\Catalog\catcache.bin (base64 JSON of the library catalog)
//! - launch: com.epicgames.launcher://apps/<ns>%3A<itemId>%3A<AppName>?action=launch&silent=true
//! - install: the launcher is started in the tray (-silent), then gets ...?action=install;
//!   only its small "install location" dialog shows, the download runs in the background.
use std::path::PathBuf;

use serde::Deserialize;

use crate::error::Result;
use crate::library::models::{Game, PlatformId};
use crate::sys;

use super::{launch_in_background, Platform, Progress};

/// EpicGamesLauncher.exe from the registered URL handler (what Windows runs for epic links).
fn launcher_exe() -> Option<PathBuf> {
    let cmd = sys::reg_str(sys::Hive::LocalMachine, r"SOFTWARE\Classes\com.epicgames.launcher\shell\open\command", "")?;
    let exe = cmd.trim().strip_prefix('"')?.split('"').next()?.to_string();
    Some(PathBuf::from(exe)).filter(|p| p.is_file())
}

pub struct Epic;

fn data_dir() -> PathBuf {
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    PathBuf::from(pd).join(r"Epic\EpicGamesLauncher\Data")
}

fn manifests_dir() -> PathBuf {
    data_dir().join("Manifests")
}

/// Owned games from the launcher's catalog cache: (title, "ns:itemId:appName").
fn owned_catalog() -> Vec<(String, String)> {
    use base64::Engine;
    let Ok(raw) = std::fs::read(data_dir().join(r"Catalog\catcache.bin")) else { return Vec::new() };
    let raw: Vec<u8> = raw.into_iter().filter(|b| !b.is_ascii_whitespace()).collect();
    let Ok(json) = base64::engine::general_purpose::STANDARD.decode(raw) else { return Vec::new() };
    parse_catalog(&json)
}

fn parse_catalog(json: &[u8]) -> Vec<(String, String)> {
    let Ok(items) = serde_json::from_slice::<Vec<serde_json::Value>>(json) else { return Vec::new() };
    items
        .iter()
        .filter_map(|it| {
            let is_game = it["categories"].as_array()?.iter().any(|c| c["path"].as_str() == Some("games"));
            if !is_game || it.get("mainGameItem").is_some_and(|m| !m.is_null()) {
                return None; // DLC / add-ons
            }
            let release = it["releaseInfo"].as_array()?.iter().find(|r| {
                r["platform"].as_array().is_none_or(|p| p.iter().any(|x| x.as_str() == Some("Windows")))
            })?;
            let app = release["appId"].as_str()?;
            let id = format!("{}:{}:{}", it["namespace"].as_str()?, it["id"].as_str()?, app);
            Some((it["title"].as_str()?.to_string(), id))
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Item {
    display_name: String,
    app_name: String,
    catalog_namespace: String,
    catalog_item_id: String,
    install_location: String,
    #[serde(default)]
    install_size: Option<u64>,
    #[serde(default)]
    main_game_app_name: String,
    #[serde(default)]
    app_categories: Vec<String>,
    #[serde(default, rename = "bIsIncompleteInstall")]
    incomplete: bool,
}

impl Platform for Epic {
    fn id(&self) -> PlatformId {
        PlatformId::Epic
    }
    fn name(&self) -> &'static str {
        "Epic Games"
    }
    fn install_path(&self) -> Option<String> {
        let d = manifests_dir();
        d.is_dir().then(|| d.to_string_lossy().to_string())
    }
    fn scan_games(&self) -> Result<Vec<Game>> {
        let Ok(dir) = std::fs::read_dir(manifests_dir()) else { return Ok(Vec::new()) };
        let mut games = Vec::new();
        for e in dir.flatten() {
            if e.path().extension().is_none_or(|x| x != "item") {
                continue;
            }
            let Ok(s) = std::fs::read_to_string(e.path()) else { continue };
            let Ok(it) = serde_json::from_str::<Item>(&s) else { continue };
            let is_dlc = !it.main_game_app_name.is_empty() && it.main_game_app_name != it.app_name;
            if is_dlc || !it.app_categories.iter().any(|c| c == "games") {
                continue;
            }
            games.push(Game {
                key: format!("epic:{}", it.app_name),
                title: it.display_name,
                platform: PlatformId::Epic,
                // Launch id: namespace:itemId:appName
                app_id: format!("{}:{}:{}", it.catalog_namespace, it.catalog_item_id, it.app_name),
                owner_account_id: None,
                launch_account_id: None,
                owners: Vec::new(),
                guarded: false,
                installed: !it.incomplete && PathBuf::from(&it.install_location).is_dir(),
                install_dir: Some(it.install_location),
                size_bytes: it.install_size,
                playtime_minutes: None,
                last_played: None,
                store_id: None,
            });
        }
        // Owned but not installed.
        for (title, id) in owned_catalog() {
            let app = id.rsplit(':').next().unwrap_or_default().to_string();
            if games.iter().any(|g| g.key == format!("epic:{app}")) {
                continue;
            }
            let mut g = Game::installed(PlatformId::Epic, &app, &title, &id, None);
            g.installed = false;
            games.push(g);
        }
        Ok(games)
    }
    fn launch(&self, game: &Game, progress: Progress) -> Result<()> {
        if !game.installed {
            return install(game, progress);
        }
        progress("تشغيل اللعبة عبر Epic في الخلفية…");
        let id = game.app_id.replace(':', "%3A");
        let url = format!("com.epicgames.launcher://apps/{id}?action=launch&silent=true");
        let exe = launcher_exe();
        let start = || -> Result<()> {
            match &exe {
                Some(e) => sys::spawn(e, &[&url])?,
                None => sys::open_url(&url)?,
            }
            Ok(())
        };
        launch_in_background(game, &["epicgameslauncher.exe", "epicwebhelper.exe"], true, progress, &start)
    }
}

/// Start the launcher in the tray if needed, then ask it to install the game.
fn install(game: &Game, progress: Progress) -> Result<()> {
    let Some(exe) = launcher_exe() else { return crate::error::msg("Epic Games Launcher مو مثبت.") };
    if !sys::process_running("EpicGamesLauncher.exe") {
        progress("تشغيل Epic في الخلفية…");
        sys::spawn(&exe, &["-silent"])?;
        // The launcher ignores links while it is still starting.
        std::thread::sleep(std::time::Duration::from_secs(12));
    }
    progress("اختر مكان التثبيت في نافذة Epic الصغيرة، والتحميل يكمل في الخلفية…");
    let url = format!("com.epicgames.launcher://apps/{}?action=install&silent=true", game.app_id.replace(':', "%3A"));
    sys::spawn(&exe, &[&url])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalog_keeps_games_only() {
        let json = br#"[
          {"id":"a1","namespace":"ns1","title":"Game One","categories":[{"path":"games"},{"path":"applications"}],
           "releaseInfo":[{"appId":"GameOne","platform":["Windows","Mac"]}]},
          {"id":"d1","namespace":"ns1","title":"Game One DLC","categories":[{"path":"addons"}],"mainGameItem":{"id":"a1"},
           "releaseInfo":[{"appId":"Dlc","platform":["Windows"]}]},
          {"id":"m1","namespace":"ns2","title":"Mac Only","categories":[{"path":"games"}],"releaseInfo":[{"appId":"Mac","platform":["Mac"]}]}
        ]"#;
        assert_eq!(super::parse_catalog(json), vec![("Game One".to_string(), "ns1:a1:GameOne".to_string())]);
    }
}
