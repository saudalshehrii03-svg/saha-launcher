//! User settings, stored as JSON in the app config dir. Mirrored in `src/lib/types.ts`.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Theme {
    pub accent: String,
    pub accent2: String,
    /// Window background.
    pub bg: String,
    /// Background glow strength, 0–200 (%).
    pub glow: u32,
    /// Glass opacity, 0–200 (%).
    pub glass: u32,
    /// Glass blur in px.
    pub blur: u32,
}

impl Default for Theme {
    fn default() -> Self {
        Theme { accent: "#ff2a4d".into(), accent2: "#8a0f24".into(), bg: "#030304".into(), glow: 60, glass: 100, blur: 28 }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub name: String,
    pub bio: String,
    /// Paths of saved images (GIF/WebP animations allowed) in the media dir.
    pub avatar: String,
    pub header: String,
}

/// A game the user added by hand (any .exe: other stores, emulators, standalone games).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomGame {
    pub id: String,
    pub title: String,
    pub exe: String,
    pub args: String,
}

/// Extra steps around a game's launch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LaunchHook {
    /// Command run (hidden) before the game starts, e.g. closing a heavy app.
    pub before: String,
    /// Command run after the game closes.
    pub after: String,
    /// Switch Windows to the High performance power plan while playing.
    pub boost: bool,
}

/// A Steam store game the user wants; Rallyport tells them when it goes on sale.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WishItem {
    pub app_id: u64,
    pub name: String,
    pub image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Game key -> account id that must be used for it ("forced account per game").
    pub pinned_accounts: HashMap<String, String>,
    /// Rule key (game key, or "group:cod" for every Call of Duty) -> accounts the game
    /// must never launch on (the account is banned in that game).
    pub blocked_accounts: HashMap<String, Vec<String>>,
    /// Old (v0.2) Call of Duty ban list, moved into `blocked_accounts` on load.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cod_banned_accounts: Vec<String>,
    /// Main Steam account: every game it owns launches on it (CoD rule still applies).
    /// Empty = the account that owns the most games.
    pub primary_account: String,
    pub favorites: Vec<String>,
    /// Games hidden from the library (tools, demos...).
    pub hidden: Vec<String>,
    /// Minimize Saha while a game runs, bring it back when the game closes.
    pub minimize_on_play: bool,
    pub theme: Theme,
    /// Optional SteamGridDB API key for covers of games not on Steam.
    pub steamgriddb_key: String,
    /// Steam Web API key: lists every owned game (not only installed ones).
    pub steam_api_key: String,
    /// Nexus Mods personal API key (installing mods).
    pub nexus_key: String,
    /// Anthropic API key: Claude writes mod/game descriptions in Saudi Arabic.
    pub anthropic_key: String,
    /// "glass" (glows) or "amoled" (pure black).
    pub mode: String,
    pub profile: Profile,
    /// Game key -> custom poster paths; several = slideshow.
    pub custom_covers: HashMap<String, Vec<String>>,
    pub custom_games: Vec<CustomGame>,
    /// Game key -> backlog status: "playing" | "backlog" | "done" | "dropped".
    pub status: HashMap<String, String>,
    pub launch_hooks: HashMap<String, LaunchHook>,
    pub wishlist: Vec<WishItem>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            pinned_accounts: HashMap::new(),
            blocked_accounts: HashMap::new(),
            cod_banned_accounts: Vec::new(),
            primary_account: String::new(),
            favorites: Vec::new(),
            hidden: Vec::new(),
            minimize_on_play: true,
            theme: Theme::default(),
            steamgriddb_key: String::new(),
            steam_api_key: String::new(),
            nexus_key: String::new(),
            anthropic_key: String::new(),
            mode: "glass".into(),
            profile: Profile::default(),
            custom_covers: HashMap::new(),
            custom_games: Vec::new(),
            status: HashMap::new(),
            launch_hooks: HashMap::new(),
            wishlist: Vec::new(),
        }
    }
}

static DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// App config dir (settings.json, playtime.json, art.json).
pub fn dir() -> Option<&'static PathBuf> {
    DIR.get()
}

pub fn read_json<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    dir()
        .and_then(|d| std::fs::read_to_string(d.join(name)).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn write_json<T: Serialize>(name: &str, value: &T) -> Result<()> {
    if let Some(d) = dir() {
        std::fs::create_dir_all(d)?;
        std::fs::write(d.join(name), serde_json::to_string_pretty(value)?)?;
    }
    Ok(())
}

impl Settings {
    /// Moves settings from older versions into their current place.
    pub fn migrate(&mut self) {
        if !self.cod_banned_accounts.is_empty() {
            let list = self.blocked_accounts.entry(crate::accounts::rules::COD_GROUP.to_string()).or_default();
            for id in self.cod_banned_accounts.drain(..) {
                if !list.contains(&id) {
                    list.push(id);
                }
            }
        }
    }
}

pub fn load() -> Settings {
    let mut s: Settings = read_json("settings.json");
    if !s.cod_banned_accounts.is_empty() {
        s.migrate();
        let _ = save(&s);
    }
    s
}

pub fn save(s: &Settings) -> Result<()> {
    write_json("settings.json", s)
}
