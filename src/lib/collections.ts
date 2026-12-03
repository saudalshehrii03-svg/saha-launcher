import type { Game, GameStatus, Settings } from "./types";

export const STATUS: [GameStatus, string][] = [
  ["playing", "ألعبها الحين"],
  ["backlog", "أبي ألعبها"],
  ["done", "خلّصتها"],
  ["dropped", "تركتها"],
];

const YEAR = 365 * 24 * 3600;

/** Smart lists in the library: by backlog status, or built from playtime and size. */
export const SMART: { id: string; label: string; test: (g: Game, s: Settings) => boolean }[] = [
  ...STATUS.map(([id, label]) => ({ id, label, test: (g: Game, s: Settings) => s.status[g.key] === id })),
  { id: "never", label: "ما لعبتها أبداً", test: (g) => !g.playtimeMinutes && !g.lastPlayed },
  { id: "old", label: "ما لعبتها من سنة", test: (g) => !!g.lastPlayed && Date.now() / 1000 - g.lastPlayed > YEAR },
  { id: "most", label: "أكثر من ٥٠ ساعة", test: (g) => (g.playtimeMinutes ?? 0) >= 50 * 60 },
  { id: "big", label: "تاخذ أكثر من ٥٠ GB", test: (g) => (g.sizeBytes ?? 0) >= 50e9 },
];

export const statusLabel = (s?: GameStatus) => STATUS.find(([id]) => id === s)?.[1];
