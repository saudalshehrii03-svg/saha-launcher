# Rallyport

**One launcher for every game library.** Rallyport is the rally point for your games: it brings Steam, Epic, Rockstar, GOG, EA, Ubisoft, Battle.net and Xbox into one library and launches each game straight from there.

> Windows · free and open source (MIT) · Arabic UI first, English coming

## Features
- **One library.** Rallyport finds every installed launcher and game by itself. Add a Steam Web API key and it also shows the games you own but haven't installed.
- **Multiple Steam accounts, no manual switching.** Rallyport finds the accounts signed in on your PC and knows which one owns each game. When you press Play it switches to the right account for you. It never asks for or stores a password.
- **Per-game account rules.** Set "always launch on…" or "never launch on…" for any game, for example to keep a game off an account that's banned in it. Rallyport checks the signed-in account again right before launch.
- **Mods without the hassle.** Browse Nexus Mods inside the game's page and install with one click. Mods can be turned on and off or removed cleanly, and mods you installed by hand are detected too. Online games such as GTA Online, Call of Duty, CS2 and Fortnite are blocked from mods to keep you safe from bans.
- **Game pages.** See how many people are playing right now, the game's awards, and the cheapest price from trusted stores.
- **Your style.** Theme colors, glass or AMOLED mode, custom posters, and a profile with animated avatars.
- **Built-in playtime tracking** for every platform. Rallyport also minimizes itself while you play.

## Sign-in & privacy
Rallyport has **no account of its own**: no sign-up and no servers. Everything stays on your PC.
- **Steam:** accounts are read from the Steam client on your PC (`loginusers.vdf`). Sign in once in Steam with "Remember me" and that's it.
- **Optional keys** (Settings), stored only on your PC:
  - Steam Web API key: shows owned games that aren't installed, and flags accounts that have game bans.
  - SteamGridDB: covers for games that aren't on Steam.
  - Nexus Mods: mod downloads.

## Build
```
npm install
npm run tauri dev     # development
npm run tauri build   # installer (NSIS)
```
You need Node 20+, stable Rust, Visual Studio Build Tools and WebView2.

## Layout
```
src/                    UI (React 19 + TypeScript + Vite)
src-tauri/src/
  platforms/            one scanner/launcher per store
  accounts/             Steam account rules + automatic switching
  mods/                 Nexus browsing, install, hand-installed mod detection
  library/models.rs     shared models (mirrored in src/lib/types.ts)
```
More details in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

### بالعربي
**Rallyport** يعني «ميناء التجمّع»: لانشر واحد يغنيك عن باقي اللانشرات. يجمع ألعابك من كل المنصات في مكتبة وحدة، ويشغّل كل لعبة من الحساب اللي يملكها بدون تبديل يدوي، ويثبّت المودات بضغطة. ما يحتاج تسجيل، وكل شي يبقى على جهازك.

## License
[MIT](LICENSE)
