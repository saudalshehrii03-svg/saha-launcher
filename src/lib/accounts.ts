// Mirrors src-tauri/src/accounts/rules.rs.
import type { Account, Game, Settings } from "./types";

export const COD_GROUP = "group:cod";

export const isCod = (title: string) => /call of duty|warzone/i.test(title);

/** Call of Duty titles share one rule, other games use their own key. */
export const ruleKey = (g: Pick<Game, "key" | "title">) => (isCod(g.title) ? COD_GROUP : g.key);

export const blockedFor = (s: Settings, g: Pick<Game, "key" | "title">) => s.blockedAccounts[ruleKey(g)] ?? [];

/** Accounts that own the game. */
export const ownersOf = (g: Game) => [...new Set([g.ownerAccountId, ...(g.owners ?? [])].filter(Boolean) as string[])];

/** How many games each account owns. */
export function ownedCount(games: Game[], id: string) {
  return games.filter((g) => g.platform === "steam" && ownersOf(g).includes(id)).length;
}

/** Main account: the chosen one, else the one owning the most games (same as the backend). */
export function primaryOf(s: Settings, accounts: Account[], games: Game[]) {
  if (accounts.some((a) => a.id === s.primaryAccount)) return s.primaryAccount;
  return [...accounts].sort((x, y) => ownedCount(games, y.id) - ownedCount(games, x.id))[0]?.id;
}

/** Readable name of a rule key ("group:cod" or a game key). */
export function ruleName(key: string, games: Game[]) {
  if (key === COD_GROUP) return "Call of Duty (كل الأجزاء)";
  return games.find((g) => g.key === key)?.title ?? key;
}
