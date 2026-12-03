import { useEffect, useState } from "react";
import { Icon } from "../components/ui";
import { api } from "../lib/api";
import type { FreeGame, StoreItem } from "../lib/types";
import type { Store } from "../lib/useLibrary";
import type { Nav } from "../App";

const SECTIONS: [string, string][] = [
  ["new_releases", "جديد"],
  ["top_sellers", "الأكثر مبيعاً"],
  ["specials", "العروض"],
  ["coming_soon", "قادمة قريباً"],
  ["free", "مجاني في Epic"],
  ["wishlist", "قائمة أمنياتي"],
];

export default function StorePage({ store, nav }: { store: Store; nav: Nav }) {
  const [data, setData] = useState<Record<string, StoreItem[]> | null>(null);
  const [sec, setSec] = useState("new_releases");
  const [q, setQ] = useState("");
  const [results, setResults] = useState<StoreItem[] | null>(null);

  const [free, setFree] = useState<FreeGame[] | null>(null);
  const [wish, setWish] = useState<StoreItem[] | null>(null);
  const wishlist = store.settings.wishlist;
  useEffect(() => {
    api.storeFeatured().then(setData).catch(() => setData({}));
  }, []);
  useEffect(() => {
    if (sec === "free" && !free) api.freeGames().then(setFree).catch(() => setFree([]));
  }, [sec, free]);
  useEffect(() => {
    if (sec !== "wishlist") return;
    api
      .wishlistPrices(wishlist.map((w) => w.appId))
      .then((prices) => setWish(wishlist.map((w) => ({ ...(prices.find((p) => p.appId === w.appId) ?? { discount: 0 }), appId: w.appId, name: w.name, image: w.image }))))
      .catch(() => setWish(wishlist.map((w) => ({ ...w, discount: 0 }))));
  }, [sec, wishlist]);
  useEffect(() => {
    if (!q.trim()) return setResults(null);
    const t = setTimeout(() => api.storeSearch(q).then(setResults).catch(() => setResults([])), 350);
    return () => clearTimeout(t);
  }, [q]);

  const owned = new Set(store.lib.games.filter((g) => g.platform === "steam").map((g) => g.appId));
  const items = results ?? (sec === "wishlist" ? wish ?? [] : data?.[sec] ?? []);
  const featured = !results && sec !== "wishlist" ? items[0] : undefined;

  return (
    <section>
      <div className="topbar">
        <label className="search glass">
          <Icon name="search" size={19} />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="ابحث في متجر ستيم" />
        </label>
      </div>
      <h1 className="page-title">المتجر</h1>
      {!results && (
        <div className="chips">
          {SECTIONS.map(([id, label]) => (
            <button key={id} className={`chip ${sec === id ? "on" : "glass"}`} onClick={() => setSec(id)}>{label}</button>
          ))}
        </div>
      )}
      {!results && sec === "free" && <FreeGames games={free} />}
      {!results && sec === "wishlist" && wishlist.length === 0 && (
        <p className="lead">قائمتك فاضية. افتح صفحة أي لعبة من المتجر واضغط «أضف لقائمة الأمنيات»، وRallyport يعلمك إذا نزل سعرها.</p>
      )}
      {sec !== "free" && !data && <div className="loading glass"><span className="spinner" /> جاري تحميل المتجر…</div>}
      {sec !== "free" && featured && (
        <button className="store-hero glass" onClick={() => nav.go({ page: "game", appId: featured.appId, title: featured.name })}>
          <img src={featured.image} alt="" />
          <div>
            <span className="kicker">{SECTIONS.find((s) => s[0] === sec)?.[1]}</span>
            <h2 className="en">{featured.name}</h2>
            <Price item={featured} owned={owned.has(String(featured.appId))} />
          </div>
        </button>
      )}
      {(sec !== "free" || results) && <div className="store-grid" key={sec + (results ? "s" : "")}>
        {items.slice(featured ? 1 : 0).map((it, i) => (
          <button key={it.appId} className="store-card glass" style={{ animationDelay: `${Math.min(i, 20) * 25}ms` }} onClick={() => nav.go({ page: "game", appId: it.appId, title: it.name })}>
            <img src={it.image} alt="" loading="lazy" />
            <b className="en">{it.name}</b>
            <Price item={it} owned={owned.has(String(it.appId))} />
          </button>
        ))}
      </div>}
      {results && results.length === 0 && <p className="lead">ما فيه نتائج.</p>}
    </section>
  );
}

function Price({ item, owned }: { item: StoreItem; owned: boolean }) {
  if (owned) return <span className="price owned">في مكتبتك</span>;
  return (
    <span className="price">
      {item.discount > 0 && <span className="off-badge">-{item.discount}%</span>}
      {item.price ?? ""}
    </span>
  );
}

function FreeGames({ games }: { games: FreeGame[] | null }) {
  if (!games) return <div className="loading glass"><span className="spinner" /> جاري جلب الألعاب المجانية…</div>;
  if (!games.length) return <p className="lead">ما قدرنا نجيب ألعاب Epic المجانية الحين.</p>;
  const date = (iso: string) => (iso ? new Date(iso).toLocaleDateString("ar-SA", { day: "numeric", month: "long" }) : "");
  return (
    <div className="store-grid">
      {games.map((g) => (
        <button key={g.id} className="store-card glass" onClick={() => api.openExternal(g.url)}>
          {g.image && <img src={g.image} alt="" loading="lazy" />}
          <b className="en">{g.title}</b>
          <span className="price">
            {g.when === "now" ? <span className="off-badge">مجانية</span> : "قريباً"} {g.when === "now" ? `لين ${date(g.ends)}` : `من ${date(g.ends)}`}
          </span>
        </button>
      ))}
    </div>
  );
}
