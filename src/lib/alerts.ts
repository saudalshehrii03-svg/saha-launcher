import { useEffect, useRef } from "react";
import { api } from "./api";
import type { Store } from "./useLibrary";

const SEEN = "rallyport.alerts.seen";

function seen(): string[] {
  try {
    return JSON.parse(localStorage.getItem(SEEN) || "[]");
  } catch {
    return [];
  }
}

/**
 * Once per app start: tell the user about Epic's new free games and wishlist games on sale.
 * Each alert shows once (remembered in localStorage).
 */
export function useAlerts(store: Store) {
  const done = useRef(false);
  const { settings, notify, scanning } = store;
  useEffect(() => {
    if (done.current || scanning) return;
    done.current = true;
    (async () => {
      const old = seen();
      const lines: string[] = [];
      const free = await api.freeGames().catch(() => []);
      const freeNow = free.filter((g) => g.when === "now" && !old.includes(`free:${g.id}`));
      if (freeNow.length) lines.push(`مجاني الحين في Epic: ${freeNow.map((g) => g.title).join("، ")}`);
      const ids = settings.wishlist.map((w) => w.appId);
      const prices = ids.length ? await api.wishlistPrices(ids).catch(() => []) : [];
      const sales = prices.filter((p) => p.discount > 0 && !old.includes(`sale:${p.appId}:${p.discount}`));
      for (const p of sales) {
        const name = settings.wishlist.find((w) => w.appId === p.appId)?.name ?? p.appId;
        lines.push(`تخفيض ${p.discount}% على ${name}: ${p.price ?? ""}`);
      }
      if (!lines.length) return;
      const keys = [...freeNow.map((g) => `free:${g.id}`), ...sales.map((p) => `sale:${p.appId}:${p.discount}`)];
      try {
        localStorage.setItem(SEEN, JSON.stringify([...old, ...keys].slice(-300)));
      } catch {
        /* ignore */
      }
      notify("alerts", `🔔 ${lines.join(" · ")}`, "done");
    })();
  }, [scanning, settings.wishlist, notify]);
}
