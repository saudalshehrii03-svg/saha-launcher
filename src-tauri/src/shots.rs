//! The player's own screenshots of a game:
//! - Steam: userdata/<id32>/760/remote/<appid>/screenshots/*.jpg (every account)
//! - Xbox Game Bar: %USERPROFILE%\Videos\Captures (files start with the game's window title)
use std::path::{Path, PathBuf};

use crate::library::models::{Game, PlatformId};
use crate::platforms::steam;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shots {
    pub files: Vec<String>,
    /// Folders they came from (the app allows them in the asset scope).
    pub dirs: Vec<String>,
}

fn images(dir: &Path, filter: &dyn Fn(&str) -> bool, out: &mut Vec<(std::time::SystemTime, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        if !(name.ends_with(".jpg") || name.ends_with(".png")) || !filter(&name) {
            continue;
        }
        let t = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
        out.push((t, e.path()));
    }
}

/// Newest first, at most 60.
pub fn find(game: &Game) -> Shots {
    let mut found = Vec::new();
    let mut dirs = Vec::new();
    if game.platform == PlatformId::Steam {
        if let Some(inst) = steam::install() {
            if let Ok(users) = std::fs::read_dir(inst.root.join("userdata")) {
                for u in users.flatten() {
                    let d = u.path().join("760/remote").join(&game.app_id).join("screenshots");
                    if d.is_dir() {
                        images(&d, &|_| true, &mut found);
                        dirs.push(d);
                    }
                }
            }
        }
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let d = PathBuf::from(home).join(r"Videos\Captures");
        let title: String = game.title.to_lowercase().chars().filter(|c| c.is_alphanumeric()).take(12).collect();
        if d.is_dir() && title.len() >= 3 {
            let before = found.len();
            images(&d, &|n: &str| n.chars().filter(|c| c.is_alphanumeric()).collect::<String>().starts_with(&title), &mut found);
            if found.len() > before {
                dirs.push(d);
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    Shots {
        files: found.into_iter().take(60).map(|(_, p)| p.to_string_lossy().to_string()).collect(),
        dirs: dirs.into_iter().map(|d| d.to_string_lossy().to_string()).collect(),
    }
}
