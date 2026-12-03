//! Games the user added by hand (settings.custom_games): any .exe, launched directly.
use std::path::Path;

use crate::error::{msg, Result};
use crate::library::models::{Game, PlatformId};
use crate::settings;
use crate::sys;

use super::{Platform, Progress};

pub struct Custom;

impl Platform for Custom {
    fn id(&self) -> PlatformId {
        PlatformId::Custom
    }
    fn name(&self) -> &'static str {
        "ألعاب مضافة"
    }
    fn install_path(&self) -> Option<String> {
        (!settings::load().custom_games.is_empty()).then(String::new)
    }
    fn scan_games(&self) -> Result<Vec<Game>> {
        Ok(settings::load()
            .custom_games
            .iter()
            .map(|c| {
                let dir = Path::new(&c.exe).parent().map(|d| d.to_string_lossy().to_string());
                let mut g = Game::installed(PlatformId::Custom, &c.id, &c.title, &c.id, dir);
                g.installed = Path::new(&c.exe).is_file();
                g
            })
            .collect())
    }
    fn launch(&self, game: &Game, progress: Progress) -> Result<()> {
        let s = settings::load();
        let Some(c) = s.custom_games.iter().find(|c| c.id == game.app_id) else { return msg("اللعبة مو موجودة في قائمتك.") };
        let exe = Path::new(&c.exe);
        if !exe.is_file() {
            return msg(format!("الملف مو موجود: {}", c.exe));
        }
        progress("تشغيل اللعبة…");
        let ext = exe.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "lnk" || ext == "url" {
            sys::open_url(&c.exe)?; // shortcuts open through the shell
            return Ok(());
        }
        let args = split_args(&c.args);
        sys::spawn(exe, &args.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(())
    }
}

/// Split a command line, keeping "quoted parts" together.
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for ch in s.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn split_args_keeps_quotes() {
        assert_eq!(super::split_args(r#"-fullscreen "C:\My Games\rom.iso"  -x"#), vec!["-fullscreen", r"C:\My Games\rom.iso", "-x"]);
    }
}
