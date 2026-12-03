import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Art, Details, FreeGame, ExternalMod, InstalledMod, Library, ModInfo, ModSupport, Settings, StorageReport, StoreItem } from "./types";

type Prog = { key: string; message: string };

// Thin typed wrappers around Tauri commands (src-tauri/src/commands.rs).
export const api = {
  appInfo: () => invoke<{ name: string; version: string }>("app_info"),
  scanLibrary: () => invoke<Library>("scan_library"),
  fetchArt: () => invoke<Record<string, Art>>("fetch_art"),
  syncOwned: () => invoke<number>("sync_owned"),
  gameDetails: (title: string, steamAppId?: number) => invoke<Details>("game_details", { title, steamAppId: steamAppId ?? null }),
  storeFeatured: () => invoke<Record<string, StoreItem[]>>("store_featured"),
  storeCategory: (id: string) => invoke<StoreItem[]>("store_category", { id }),
  storeSearch: (term: string) => invoke<StoreItem[]>("store_search", { term }),
  launchGame: (key: string) => invoke<void>("launch_game", { key }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (value: Settings) => invoke<void>("save_settings", { value }),
  saveMedia: (name: string, data: string) => invoke<string>("save_media", { name, data }),
  modSupport: (title: string) => invoke<ModSupport>("mod_support", { title }),
  modsBrowse: (domain: string, term: string, sort: string) => invoke<ModInfo[]>("mods_browse", { domain, term, sort }),
  modPage: (domain: string, modId: number) => invoke<ModInfo>("mod_page", { domain, modId }),
  modsInstalled: () => invoke<InstalledMod[]>("mods_installed"),
  modInstall: (gameKey: string, opts: { link?: string; domain?: string; modId?: number }) =>
    invoke<InstalledMod>("mod_install", { gameKey, link: opts.link ?? null, domain: opts.domain ?? null, modId: opts.modId ?? null }),
  modSetEnabled: (id: string, enabled: boolean) => invoke<InstalledMod>("mod_set_enabled", { id, enabled }),
  modRemove: (id: string) => invoke<void>("mod_remove", { id }),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  storageReport: () => invoke<StorageReport>("storage_report"),
  gameText: (title: string, description: string) => invoke<{ arabic: string; ai: boolean }>("game_text", { title, description }),
  aiTestKey: (key: string) => invoke<void>("ai_test_key", { key }),
  /** Nexus page in a window inside Rallyport; "Mod Manager Download" there installs directly. */
  openNexus: (url: string) => invoke<void>("open_nexus", { url }),
  modsExternal: (gameKey: string) => invoke<ExternalMod[]>("mods_external", { gameKey }),
  modExternalToggle: (gameKey: string, id: string, enabled: boolean) => invoke<void>("mod_external_toggle", { gameKey, id, enabled }),
  modsCounts: () => invoke<Record<string, [number, number]>>("mods_counts"),
  modExplain: (name: string, game: string, summary: string, description: string) =>
    invoke<{ arabic: string; ai: boolean; video?: { id: string; title: string; url: string }; searchUrl: string }>("mod_explain", { name, game, summary, description }),
  /** Epic store inside Rallyport (claim free games). */
  openEpic: (url: string) => invoke<void>("open_epic", { url }),
  gameShots: (platform: string, appId: string, title: string) => invoke<{ files: string[]; dirs: string[] }>("game_shots", { platform, appId, title }),
  freeGames: () => invoke<FreeGame[]>("free_games"),
  wishlistPrices: (ids: number[]) => invoke<StoreItem[]>("wishlist_prices", { ids }),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  onLaunchProgress: (cb: (p: Prog) => void) => listen<Prog>("launch-progress", (e) => cb(e.payload)),
  onModProgress: (cb: (p: Prog) => void) => listen<Prog>("mod-progress", (e) => cb(e.payload)),
  onGameState: (cb: (p: { key: string; running: boolean }) => void) =>
    listen<{ key: string; running: boolean }>("game-state", (e) => cb(e.payload)),
};

/** Local saved image -> URL the webview can show. */
export const mediaUrl = (path: string) => (path ? convertFileSrc(path) : "");

/** Read a picked file and store it; returns the saved path. */
export async function uploadImage(file: File): Promise<string> {
  const data = await new Promise<string>((res, rej) => {
    const r = new FileReader();
    r.onload = () => res(String(r.result));
    r.onerror = rej;
    r.readAsDataURL(file);
  });
  return api.saveMedia(file.name, data);
}

/** Nexus domain -> library game key, remembered from game pages (for nxm:// links). */
export const nexusGames = {
  get(domain: string): string | undefined {
    try {
      return JSON.parse(localStorage.getItem("saha.nexus") || "{}")[domain];
    } catch {
      return undefined;
    }
  },
  set(domain: string, key: string) {
    try {
      const m = JSON.parse(localStorage.getItem("saha.nexus") || "{}");
      m[domain] = key;
      localStorage.setItem("saha.nexus", JSON.stringify(m));
    } catch {
      /* storage unavailable */
    }
  },
};
