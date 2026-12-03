//! Which account a game launches on.
//!
//! Order: forced account from settings > an owner that isn't blocked > main account > any allowed account.
//! Safety rule: a game never launches on an account the user blocked for it
//! ("this account is banned in this game"). Call of Duty titles share one rule
//! (`group:cod`), so one block covers Warzone and every CoD release.
use crate::error::{msg, Result};
use crate::library::models::{Account, Game};
use crate::settings::Settings;

pub const COD_GROUP: &str = "group:cod";

pub fn is_cod(title: &str) -> bool {
    let t = title.to_lowercase();
    t.contains("call of duty") || t.contains("warzone")
}

/// Key the block rule is stored under: CoD titles share one group, other games use their own key.
pub fn rule_key(key: &str, title: &str) -> String {
    if is_cod(title) { COD_GROUP.to_string() } else { key.to_string() }
}

/// Accounts this game must never launch on.
pub fn blocked<'s>(settings: &'s Settings, key: &str, title: &str) -> &'s [String] {
    settings.blocked_accounts.get(&rule_key(key, title)).map(Vec::as_slice).unwrap_or(&[])
}

/// The game has a block rule, so the launch is double-checked right before it starts.
pub fn guarded(settings: &Settings, key: &str, title: &str) -> bool {
    !blocked(settings, key, title).is_empty()
}

/// `Ok(None)` = launch on whatever account is signed in (no switch).
/// `primary` (main account) is used when the owner is unknown (e.g. family-shared games).
pub fn resolve<'a>(game: &Game, settings: &Settings, accounts: &'a [Account], primary: Option<&str>) -> Result<Option<&'a Account>> {
    let find = |id: &str| accounts.iter().find(|a| a.id == id);
    let pinned = settings.pinned_accounts.get(&game.key).and_then(|id| find(id));
    let owner = game.owner_account_id.as_deref().and_then(find);
    let banned = blocked(settings, &game.key, &game.title);

    if banned.is_empty() {
        return Ok(pinned.or(owner).or_else(|| primary.and_then(find)));
    }
    let ok = |a: &&Account| !banned.contains(&a.id);

    if let Some(p) = pinned {
        if !ok(&p) {
            return msg(format!("الحساب المختار لـ {} ({}) ممنوع لهذي اللعبة. غيّره من صفحة اللعبة.", game.title, p.display_name));
        }
        return Ok(Some(p));
    }
    // Any account that owns it and isn't blocked, the main account first.
    let owners = owner.into_iter().chain(game.owners.iter().filter_map(|id| find(id)));
    let mut owners: Vec<&Account> = owners.filter(ok).collect();
    owners.sort_by_key(|a| Some(a.id.as_str()) != primary);
    if let Some(o) = owners.first() {
        return Ok(Some(o));
    }
    if let Some(p) = primary.and_then(find).filter(ok) {
        return Ok(Some(p));
    }
    let mut allowed = accounts.iter().filter(ok);
    match (allowed.next(), allowed.next()) {
        (Some(a), None) => Ok(Some(a)),
        (None, _) => msg(format!("كل حساباتك ممنوعة لـ {}، ما فيه حساب آمن للتشغيل.", game.title)),
        _ => msg(format!("فيه أكثر من حساب مسموح لـ {}. اختر الحساب من صفحة اللعبة.", game.title)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::models::PlatformId;

    fn acc(id: &str) -> Account {
        Account { platform: PlatformId::Steam, id: id.into(), display_name: id.into(), login_name: Some(id.into()), active: false, avatar: None, game_bans: None }
    }
    fn game(title: &str, owner: Option<&str>, owners: &[&str]) -> Game {
        let mut g = Game::installed(PlatformId::Steam, "1", title, "1", None);
        g.owner_account_id = owner.map(str::to_string);
        g.owners = owners.iter().map(|s| s.to_string()).collect();
        g
    }

    #[test]
    fn cod_never_on_blocked_account() {
        let accounts = [acc("main"), acc("alt")];
        let mut s = Settings::default();
        s.blocked_accounts.insert(COD_GROUP.into(), vec!["main".into()]);
        // Owned by both, main is primary and blocked -> alt.
        let g = game("Call of Duty®", Some("main"), &["main", "alt"]);
        assert_eq!(resolve(&g, &s, &accounts, Some("main")).unwrap().unwrap().id, "alt");
        // Pinned to the blocked one -> refused.
        s.pinned_accounts.insert(g.key.clone(), "main".into());
        assert!(resolve(&g, &s, &accounts, Some("main")).is_err());
    }

    #[test]
    fn no_rule_means_normal_launch() {
        let accounts = [acc("main"), acc("alt")];
        let s = Settings::default();
        let g = game("Call of Duty®", Some("main"), &[]);
        assert_eq!(resolve(&g, &s, &accounts, Some("main")).unwrap().unwrap().id, "main");
    }

    #[test]
    fn old_cod_setting_migrates() {
        let mut s: Settings = serde_json::from_str(r#"{"codBannedAccounts":["main"]}"#).unwrap();
        s.migrate();
        assert_eq!(s.blocked_accounts[COD_GROUP], vec!["main".to_string()]);
        assert!(s.cod_banned_accounts.is_empty());
    }
}
