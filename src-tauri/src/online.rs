//! Online data (all keyless except owned games):
//! - owned Steam games per account: Steam Web API GetOwnedGames (user's API key), cached in owned.json
//! - game page: Steam appdetails, current players, awards (Wikidata), cheapest trusted deals (CheapShark)
//! - store browsing: Steam featured categories + search
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{msg, Result};
use crate::library::models::Account;
use crate::settings;

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).user_agent("Rallyport/0.3").build()
}

fn get_json(a: &ureq::Agent, url: &str, query: &[(&str, &str)]) -> Option<Value> {
    let mut r = a.get(url);
    for (k, v) in query {
        r = r.query(k, v);
    }
    r.call().ok()?.into_json().ok()
}

// ---------- owned Steam games ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Owned {
    pub app_id: u64,
    pub name: String,
    pub playtime: u64,
    pub last_played: u64,
}

pub const OWNED_FILE: &str = "owned.json";
pub const BANS_FILE: &str = "bans.json";

/// Account id64 -> number of game bans on it (cache).
pub fn bans_cached() -> HashMap<String, u32> {
    settings::read_json(BANS_FILE)
}

/// Game bans per account (GetPlayerBans), a hint so the user knows which account
/// needs a block rule. Steam doesn't say which game, so the rule stays the user's choice.
fn sync_bans(a: &ureq::Agent, key: &str, accounts: &[Account]) {
    let ids: Vec<&str> = accounts.iter().map(|a| a.id.as_str()).collect();
    let Some(v) = get_json(a, "https://api.steampowered.com/ISteamUser/GetPlayerBans/v1/", &[("key", key), ("steamids", &ids.join(","))]) else {
        return;
    };
    let bans: HashMap<String, u32> = v["players"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p["SteamId"].as_str()?.to_string(), p["NumberOfGameBans"].as_u64()? as u32)))
        .collect();
    let _ = settings::write_json(BANS_FILE, &bans);
}

/// Account id64 -> owned games (cache).
pub fn owned_cached() -> HashMap<String, Vec<Owned>> {
    settings::read_json(OWNED_FILE)
}

/// Refresh owned games for every Steam account. Returns how many accounts answered.
pub fn sync_owned(accounts: &[Account]) -> Result<usize> {
    let key = settings::load().steam_api_key.trim().to_string();
    if key.is_empty() {
        return msg("أضف مفتاح Steam Web API من الإعدادات عشان تظهر كل ألعابك.");
    }
    let a = agent();
    sync_bans(&a, &key, accounts);
    let mut all = owned_cached();
    let mut ok = 0;
    for acc in accounts {
        let Some(v) = get_json(
            &a,
            "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/",
            &[("key", &key), ("steamid", &acc.id), ("include_appinfo", "1"), ("include_played_free_games", "1")],
        ) else {
            continue;
        };
        let Some(games) = v["response"]["games"].as_array() else { continue }; // private profile
        all.insert(
            acc.id.clone(),
            games
                .iter()
                .filter_map(|g| {
                    Some(Owned {
                        app_id: g["appid"].as_u64()?,
                        name: g["name"].as_str()?.to_string(),
                        playtime: g["playtime_forever"].as_u64().unwrap_or(0),
                        last_played: g["rtime_last_played"].as_u64().unwrap_or(0),
                    })
                })
                .collect(),
        );
        ok += 1;
    }
    settings::write_json(OWNED_FILE, &all)?;
    if ok == 0 {
        return msg("ستيم ما رجّع ألعاب. تأكد من المفتاح، وإن «تفاصيل الألعاب» في خصوصية كل حساب عامة.");
    }
    Ok(ok)
}

// ---------- game page ----------

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deal {
    pub store: String,
    /// "official" (the publisher/platform store) or "authorized" (licensed reseller).
    pub trust: String,
    pub price: String,
    pub retail: String,
    pub savings: u32,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub steam_app_id: Option<u64>,
    pub name: String,
    pub description: String,
    pub background: Option<String>,
    pub screenshots: Vec<String>,
    pub genres: Vec<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub release_date: String,
    pub metacritic: Option<u64>,
    pub price: Option<String>,
    pub current_players: Option<u64>,
    pub awards: Vec<String>,
    pub goty: bool,
    pub deals: Vec<Deal>,
}

fn strs(v: &Value, field: &str) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().filter_map(|x| (if field.is_empty() { x } else { &x[field] }).as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// Find a Steam app id by title (exact-ish match).
pub fn steam_search_id(a: &ureq::Agent, title: &str) -> Option<u64> {
    let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let v = get_json(a, "https://store.steampowered.com/api/storesearch/", &[("term", title), ("l", "english"), ("cc", "US")])?;
    let want = norm(title);
    v["items"].as_array()?.iter().find_map(|i| {
        let n = norm(i["name"].as_str()?);
        (n == want || (want.len() >= 6 && (n.starts_with(&want) || want.starts_with(&n)))).then(|| i["id"].as_u64()).flatten()
    })
}

fn players(a: &ureq::Agent, id: u64) -> Option<u64> {
    let v = get_json(a, "https://api.steampowered.com/ISteamUserStats/GetNumberOfCurrentPlayers/v1/", &[("appid", &id.to_string())])?;
    v["response"]["player_count"].as_u64()
}

fn awards(a: &ureq::Agent, id: u64) -> Vec<String> {
    let q = format!(
        "SELECT DISTINCT ?awardLabel WHERE {{ ?g wdt:P1733 \"{id}\" . ?g wdt:P166 ?award . \
         SERVICE wikibase:label {{ bd:serviceParam wikibase:language \"ar,en\". }} }} LIMIT 40"
    );
    get_json(a, "https://query.wikidata.org/sparql", &[("query", &q), ("format", "json")])
        .and_then(|v| v["results"]["bindings"].as_array().cloned())
        .map(|b| b.iter().filter_map(|x| x["awardLabel"]["value"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn store_names(a: &ureq::Agent) -> &'static HashMap<String, String> {
    static STORES: OnceLock<HashMap<String, String>> = OnceLock::new();
    STORES.get_or_init(|| {
        get_json(a, "https://www.cheapshark.com/api/1.0/stores", &[])
            .and_then(|v| v.as_array().cloned())
            .map(|s| {
                s.iter()
                    .filter_map(|x| Some((x["storeID"].as_str()?.to_string(), x["storeName"].as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Only these stores are shown: platform stores and well-known licensed resellers.
/// (CheapShark already excludes grey-market key sites like G2A/Kinguin; this list is stricter.)
const TRUSTED: &[(&str, &str)] = &[
    ("Steam", "official"),
    ("GOG", "official"),
    ("Epic Games Store", "official"),
    ("Ubisoft Store", "official"),
    ("Uplay", "official"),
    ("Origin", "official"),
    ("EA", "official"),
    ("Blizzard Shop", "official"),
    ("Humble Store", "authorized"),
    ("Fanatical", "authorized"),
    ("GreenManGaming", "authorized"),
    ("GamersGate", "authorized"),
    ("Gamesplanet", "authorized"),
    ("WinGameStore", "authorized"),
    ("IndieGala Store", "authorized"),
    ("GameBillet", "authorized"),
];

fn trust(store: &str) -> Option<&'static str> {
    TRUSTED.iter().find(|(name, _)| store.starts_with(name)).map(|(_, t)| *t)
}

/// Cheapest offers from trusted stores only.
fn deals(a: &ureq::Agent, steam_id: Option<u64>, title: &str) -> Vec<Deal> {
    let found = match steam_id {
        Some(id) => get_json(a, "https://www.cheapshark.com/api/1.0/games", &[("steamAppID", &id.to_string())]),
        None => get_json(a, "https://www.cheapshark.com/api/1.0/games", &[("title", title), ("exact", "1"), ("limit", "1")]),
    };
    let Some(game_id) = found.as_ref().and_then(|v| v[0]["gameID"].as_str()) else { return Vec::new() };
    let Some(info) = get_json(a, "https://www.cheapshark.com/api/1.0/games", &[("id", game_id)]) else { return Vec::new() };
    let stores = store_names(a);
    let mut out: Vec<Deal> = info["deals"]
        .as_array()
        .map(|d| {
            d.iter()
                .filter_map(|x| {
                    let deal = x["dealID"].as_str()?;
                    let store = stores.get(x["storeID"].as_str()?)?.clone();
                    let trust = trust(&store)?.to_string();
                    Some(Deal {
                        store,
                        trust,
                        price: format!("${}", x["price"].as_str()?),
                        retail: format!("${}", x["retailPrice"].as_str().unwrap_or("")),
                        savings: x["savings"].as_str().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0).round() as u32,
                        url: format!("https://www.cheapshark.com/redirect?dealID={deal}"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| {
        let p = |d: &Deal| d.price.trim_start_matches('$').parse::<f64>().unwrap_or(f64::MAX);
        p(a).total_cmp(&p(b))
    });
    out.truncate(4);
    out
}

pub fn details(title: &str, steam_app_id: Option<u64>) -> Details {
    let a = agent();
    let id = steam_app_id.or_else(|| steam_search_id(&a, title));
    let mut d = Details { steam_app_id: id, name: title.to_string(), ..Default::default() };
    std::thread::scope(|s| {
        let app = s.spawn(|| {
            id.and_then(|id| {
                get_json(&a, "https://store.steampowered.com/api/appdetails", &[("appids", &id.to_string()), ("l", "arabic"), ("cc", "SA")])
                    .map(|v| v[id.to_string()]["data"].clone())
            })
        });
        let pl = s.spawn(|| id.and_then(|id| players(&a, id)));
        let aw = s.spawn(|| id.map(|id| awards(&a, id)).unwrap_or_default());
        let dl = s.spawn(|| deals(&a, id, title));
        if let Some(Some(v)) = app.join().ok().filter(|v| v.as_ref().is_some_and(|v| !v.is_null())) {
            d.name = v["name"].as_str().unwrap_or(title).to_string();
            d.description = v["short_description"].as_str().unwrap_or("").to_string();
            d.background = v["background_raw"].as_str().or(v["background"].as_str()).map(str::to_string);
            d.screenshots = strs(&v["screenshots"], "path_full").into_iter().take(8).collect();
            d.genres = strs(&v["genres"], "description");
            d.developers = strs(&v["developers"], "");
            d.publishers = strs(&v["publishers"], "");
            d.release_date = v["release_date"]["date"].as_str().unwrap_or("").to_string();
            d.metacritic = v["metacritic"]["score"].as_u64();
            d.price = v["price_overview"]["final_formatted"]
                .as_str()
                .map(str::to_string)
                .or_else(|| v["is_free"].as_bool().filter(|f| *f).map(|_| "مجانية".into()));
        }
        d.current_players = pl.join().ok().flatten();
        d.awards = aw.join().unwrap_or_default();
        d.deals = dl.join().unwrap_or_default();
    });
    d.goty = d.awards.iter().any(|x| {
        let l = x.to_lowercase();
        l.contains("game of the year") || x.contains("لعبة العام") || x.contains("لعبة السنة")
    });
    d
}

// ---------- store ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreItem {
    pub app_id: u64,
    pub name: String,
    pub image: String,
    pub price: Option<String>,
    pub discount: u64,
    /// Players in game right now (most-played list).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players: Option<u64>,
}

fn header(id: u64) -> String {
    format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{id}/header.jpg")
}

fn price_str(cents: Option<u64>, currency: &str) -> Option<String> {
    cents.map(|c| if c == 0 { "مجانية".into() } else { format!("{:.2} {currency}", c as f64 / 100.0) })
}

/// Sections: new_releases, top_sellers, specials, coming_soon.
pub fn featured() -> HashMap<String, Vec<StoreItem>> {
    let a = agent();
    let Some(v) = get_json(&a, "https://store.steampowered.com/api/featuredcategories", &[("cc", "SA"), ("l", "arabic")]) else {
        return HashMap::new();
    };
    ["new_releases", "top_sellers", "specials", "coming_soon"]
        .iter()
        .map(|sec| {
            let mut seen = Vec::new();
            let items = v[*sec]["items"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|i| {
                            let id = i["id"].as_u64()?;
                            if seen.contains(&id) {
                                return None;
                            }
                            seen.push(id);
                            Some(StoreItem {
                                app_id: id,
                                name: i["name"].as_str()?.to_string(),
                                image: i["header_image"].as_str().map(str::to_string).unwrap_or_else(|| header(id)),
                                price: price_str(i["final_price"].as_u64(), i["currency"].as_str().unwrap_or("SAR")),
                                discount: i["discount_percent"].as_u64().unwrap_or(0),
                                players: None,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            (sec.to_string(), items)
        })
        .collect()
}

pub fn search(term: &str) -> Vec<StoreItem> {
    let a = agent();
    get_json(&a, "https://store.steampowered.com/api/storesearch/", &[("term", term), ("l", "arabic"), ("cc", "SA")])
        .and_then(|v| v["items"].as_array().cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(|i| {
                    let id = i["id"].as_u64()?;
                    Some(StoreItem {
                        app_id: id,
                        name: i["name"].as_str()?.to_string(),
                        image: header(id),
                        price: price_str(i["price"]["final"].as_u64(), i["price"]["currency"].as_str().unwrap_or("SAR")),
                        discount: 0,
                        players: None,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

// ---------- store categories ----------

/// Category id -> Steam store search query (`search/results/?infinite=1&...`).
/// Tag ids are Steam's public tag numbers.
fn category_query(id: &str) -> Option<&'static str> {
    Some(match id {
        "top_sellers" => "filter=topsellers",
        "popular_new" => "filter=popularnew",
        "specials" => "specials=1&filter=topsellers",
        "top_rated" => "sort_by=Reviews_DESC&filter=topsellers",
        "aaa" => "filter=topsellers&untags=492,113",
        "indie" => "tags=492&filter=topsellers",
        "souls" => "tags=29482&filter=topsellers",
        "open_world" => "tags=1695&filter=topsellers",
        "coop" => "tags=1685&filter=topsellers",
        "horror" => "tags=1667&filter=topsellers",
        "story" => "tags=1742&filter=topsellers",
        "rpg" => "tags=122&filter=topsellers",
        "fps" => "tags=1663&filter=topsellers",
        "racing" => "tags=699&filter=topsellers",
        "sports" => "tags=701&filter=topsellers",
        "strategy" => "tags=9&filter=topsellers",
        "survival" => "tags=1662&filter=topsellers",
        "roguelike" => "tags=3959&filter=topsellers",
        "simulation" => "tags=599&filter=topsellers",
        "free" => "tags=113&filter=topsellers",
        "arabic" => "supportedlang=arabic&filter=topsellers",
        _ => return None,
    })
}

fn cache() -> &'static std::sync::Mutex<HashMap<String, (std::time::Instant, Vec<StoreItem>)>> {
    static C: OnceLock<std::sync::Mutex<HashMap<String, (std::time::Instant, Vec<StoreItem>)>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// One store category, cached for 30 minutes.
pub fn category(id: &str) -> Vec<StoreItem> {
    if let Some((at, items)) = cache().lock().ok().and_then(|c| c.get(id).cloned()) {
        if at.elapsed() < Duration::from_secs(1800) && !items.is_empty() {
            return items;
        }
    }
    let items = if id == "most_played" { most_played() } else { category_query(id).map(search_page).unwrap_or_default() };
    if let Ok(mut c) = cache().lock() {
        c.insert(id.to_string(), (std::time::Instant::now(), items.clone()));
    }
    items
}

fn search_page(query: &str) -> Vec<StoreItem> {
    let url = format!("https://store.steampowered.com/search/results/?infinite=1&start=0&count=48&cc=SA&l=arabic&category1=998&{query}");
    let Some(v) = agent().get(&url).call().ok().and_then(|r| r.into_json::<Value>().ok()) else { return Vec::new() };
    parse_search_html(v["results_html"].as_str().unwrap_or_default())
}

fn between<'a>(s: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let i = s.find(start)? + start.len();
    let j = s[i..].find(end)? + i;
    Some(&s[i..j])
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").trim().to_string()
}

/// Rows of Steam's search results HTML -> items (bundles and packages skipped).
fn parse_search_html(html: &str) -> Vec<StoreItem> {
    let mut out: Vec<StoreItem> = Vec::new();
    for row in html.split("data-ds-appid=\"").skip(1) {
        let Some(id) = row.split('"').next().and_then(|v| v.parse::<u64>().ok()) else { continue };
        let row = row.split("data-ds-appid=").next().unwrap_or(row);
        let Some(name) = between(row, "<span class=\"title\">", "</span>") else { continue };
        if out.iter().any(|i| i.app_id == id) {
            continue;
        }
        let discount = between(row, "discount_pct\">", "<").and_then(|d| d.trim().trim_start_matches('-').trim_end_matches('%').parse().ok()).unwrap_or(0);
        let price = between(row, "discount_final_price", "</div>")
            .and_then(|p| p.split('>').nth(1))
            .map(unescape)
            .filter(|p| !p.is_empty())
            .map(|p| if p.to_lowercase().starts_with("free") { "مجانية".into() } else { p });
        out.push(StoreItem { app_id: id, name: unescape(name), image: header(id), price, discount, players: None });
    }
    out
}

/// Steam's live most-played chart, with how many are playing right now.
fn most_played() -> Vec<StoreItem> {
    let a = agent();
    let Some(v) = get_json(&a, "https://api.steampowered.com/ISteamChartsService/GetMostPlayedGames/v1/", &[]) else { return Vec::new() };
    let ids: Vec<u64> = v["response"]["ranks"].as_array().into_iter().flatten().filter_map(|r| r["appid"].as_u64()).take(24).collect();
    let items: Vec<Option<StoreItem>> = std::thread::scope(|s| {
        let hs: Vec<_> = ids
            .iter()
            .map(|&id| {
                let a = a.clone();
                s.spawn(move || {
                    let d = get_json(&a, "https://store.steampowered.com/api/appdetails", &[("appids", &id.to_string()), ("cc", "SA"), ("l", "arabic")])?;
                    let d = &d[id.to_string()]["data"];
                    let p = &d["price_overview"];
                    Some(StoreItem {
                        app_id: id,
                        name: d["name"].as_str()?.to_string(),
                        image: d["header_image"].as_str().map(str::to_string).unwrap_or_else(|| header(id)),
                        price: if d["is_free"].as_bool() == Some(true) { Some("مجانية".into()) } else { p["final_formatted"].as_str().map(str::to_string) },
                        discount: p["discount_percent"].as_u64().unwrap_or(0),
                        players: players(&a, id),
                    })
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().ok().flatten()).collect()
    });
    items.into_iter().flatten().collect()
}

/// Current Steam price of wishlist games (one request for all of them).
pub fn wishlist_prices(ids: &[u64]) -> Vec<StoreItem> {
    if ids.is_empty() {
        return Vec::new();
    }
    let list = ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    let a = agent();
    let Some(v) = get_json(&a, "https://store.steampowered.com/api/appdetails", &[("appids", &list), ("filters", "price_overview"), ("cc", "SA")]) else {
        return Vec::new();
    };
    ids.iter()
        .map(|id| {
            let p = &v[id.to_string()]["data"]["price_overview"];
            StoreItem {
                app_id: *id,
                name: String::new(),
                image: header(*id),
                price: p["final_formatted"].as_str().map(str::to_string).or_else(|| price_str(p["final"].as_u64(), p["currency"].as_str().unwrap_or("SAR"))),
                discount: p["discount_percent"].as_u64().unwrap_or(0),
                players: None,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeGame {
    pub id: String,
    pub title: String,
    pub image: String,
    pub url: String,
    /// "now" = free right now, "soon" = next week's free game.
    pub when: String,
    pub ends: String,
}

/// Epic's weekly free games (public endpoint, no key).
pub fn free_games() -> Vec<FreeGame> {
    let a = agent();
    let Some(v) = get_json(
        &a,
        "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions",
        &[("locale", "en-US"), ("country", "SA"), ("allowCountries", "SA")],
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in v["data"]["Catalog"]["searchStore"]["elements"].as_array().into_iter().flatten() {
        let offer = |field: &str| {
            e["promotions"][field]
                .as_array()
                .and_then(|o| o.first())
                .and_then(|o| o["promotionalOffers"].as_array())
                .and_then(|o| o.iter().find(|x| x["discountSetting"]["discountPercentage"].as_u64() == Some(0)).cloned())
        };
        let (when, o) = match (offer("promotionalOffers"), offer("upcomingPromotionalOffers")) {
            (Some(o), _) => ("now", o),
            (None, Some(o)) => ("soon", o),
            _ => continue,
        };
        let Some(title) = e["title"].as_str() else { continue };
        let image = e["keyImages"]
            .as_array()
            .and_then(|imgs| {
                ["OfferImageWide", "DieselStoreFrontWide", "Thumbnail"]
                    .iter()
                    .find_map(|t| imgs.iter().find(|i| i["type"].as_str() == Some(t)))
                    .and_then(|i| i["url"].as_str())
            })
            .unwrap_or_default()
            .to_string();
        let slug = e["catalogNs"]["mappings"]
            .as_array()
            .and_then(|m| m.first())
            .and_then(|m| m["pageSlug"].as_str())
            .or(e["productSlug"].as_str().filter(|s| !s.is_empty()))
            .map(|s| s.trim_end_matches("/home").to_string());
        out.push(FreeGame {
            id: e["id"].as_str().unwrap_or(title).to_string(),
            title: title.to_string(),
            image,
            url: slug.map(|s| format!("https://store.epicgames.com/p/{s}")).unwrap_or_else(|| "https://store.epicgames.com/free-games".into()),
            when: when.into(),
            ends: o[if when == "now" { "endDate" } else { "startDate" }].as_str().unwrap_or_default().to_string(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    /// Network: `cargo test online_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn online_live() {
        let d = super::details("ELDEN RING", Some(1245620));
        println!("name={} players={:?} goty={} awards={} deals={:?} price={:?} genres={:?}", d.name, d.current_players, d.goty, d.awards.len(), d.deals.iter().map(|x| format!("{} {}", x.store, x.price)).collect::<Vec<_>>(), d.price, d.genres);
        let f = super::featured();
        println!("featured: {:?}", f.iter().map(|(k, v)| (k.clone(), v.len())).collect::<Vec<_>>());
        let dom = crate::mods::nexus::game_domain("Cyberpunk 2077®");
        let w3 = crate::mods::nexus::game_domain("The Witcher 3: Wild Hunt — Remastered");
        println!("domains: {dom:?} {w3:?}");
        let m = crate::mods::nexus::browse("cyberpunk2077", "", "endorsements").unwrap();
        println!("mods: {} first={:?}", m.len(), m.first().map(|x| &x.name));
        let p = crate::mods::nexus::mod_page("cyberpunk2077", 107).unwrap();
        println!("page images={} desc={}", p.images.len(), p.description.chars().take(80).collect::<String>());
    }
}
#[cfg(test)]
mod store_tests {
    #[test]
    fn parses_search_rows() {
        let html = r#"<a href="https://store.steampowered.com/app/1245620/ELDEN_RING/" data-ds-appid="1245620" class="search_result_row">
          <div class="search_name"><span class="title">ELDEN RING &amp; Co</span></div>
          <div class="discount_block search_discount_block" data-price-final="12345"><div class="discount_pct">-40%</div>
          <div class="discount_prices"><div class="discount_original_price">SAR 249.00</div><div class="discount_final_price">SAR 149.40</div></div></div></a>
          <a data-ds-appid="1,2,3" class="search_result_row"><span class="title">Bundle</span></a>
          <a data-ds-appid="730" class="search_result_row"><span class="title">Counter-Strike 2</span>
          <div class="discount_prices"><div class="discount_final_price free">Free</div></div></a>"#;
        let items = super::parse_search_html(html);
        assert_eq!(items.len(), 2);
        assert_eq!((items[0].app_id, items[0].name.as_str(), items[0].discount, items[0].price.as_deref()), (1245620, "ELDEN RING & Co", 40, Some("SAR 149.40")));
        assert_eq!(items[1].price.as_deref(), Some("مجانية"));
    }
}

#[cfg(test)]
mod live_extra {
    #[test]
    #[ignore]
    fn free_and_wishlist_live() {
        for g in super::free_games() {
            println!("{} | {} | {} | {} | {}", g.when, g.title, g.url, g.ends, !g.image.is_empty());
        }
        for p in super::wishlist_prices(&[1245620, 1091500]) {
            println!("{} {:?} -{}%", p.app_id, p.price, p.discount);
        }
    }
}
