import { useEffect, useState } from "react";
import { Icon } from "../components/ui";
import { api } from "../lib/api";
import { num } from "../lib/platforms";
import type { FreeGame, StoreItem } from "../lib/types";
import type { Store } from "../lib/useLibrary";
import type { Nav } from "../App";

type Cat = { id: string; label: string; icon: string; hue: number; hint?: string };

/** Store categories. Ids map to src-tauri/src/online.rs (`category`) except the special ones. */
const GROUPS: { title: string; cats: Cat[] }[] = [
  {
    title: "الأبرز",
    cats: [
      { id: "most_played", label: "الأكثر لعباً الحين", icon: "🔥", hue: 12, hint: "عدد اللاعبين المتصلين هذي اللحظة" },
      { id: "top_sellers", label: "الأكثر مبيعاً", icon: "🏆", hue: 42 },
      { id: "popular_new", label: "جديد ومشهور", icon: "✨", hue: 280 },
      { id: "specials", label: "العروض", icon: "🏷️", hue: 150 },
      { id: "top_rated", label: "الأعلى تقييماً", icon: "⭐", hue: 52 },
      { id: "coming_soon", label: "قادمة قريباً", icon: "⏳", hue: 210 },
    ],
  },
  {
    title: "حسب الذوق",
    cats: [
      { id: "aaa", label: "ألعاب AAA", icon: "💎", hue: 190, hint: "الإنتاجات الضخمة الأكثر مبيعاً" },
      { id: "souls", label: "ألعاب سولز", icon: "⚔️", hue: 0, hint: "صعبة وتعلّمك من موتك" },
      { id: "indie", label: "ألعاب إندي", icon: "🎨", hue: 320 },
      { id: "open_world", label: "عالم مفتوح", icon: "🗺️", hue: 110 },
      { id: "coop", label: "العب مع ربعك", icon: "🤝", hue: 170, hint: "تعاونية" },
      { id: "story", label: "قصة قوية", icon: "📖", hue: 30 },
      { id: "rpg", label: "تقمّص أدوار", icon: "🧙", hue: 260 },
      { id: "fps", label: "تصويب", icon: "🎯", hue: 350 },
      { id: "horror", label: "رعب", icon: "👻", hue: 300 },
      { id: "survival", label: "نجاة", icon: "🏕️", hue: 90 },
      { id: "roguelike", label: "روغ لايت", icon: "🎲", hue: 230 },
      { id: "racing", label: "سباقات", icon: "🏎️", hue: 20 },
      { id: "sports", label: "رياضة", icon: "⚽", hue: 130 },
      { id: "strategy", label: "استراتيجية", icon: "♟️", hue: 200 },
      { id: "simulation", label: "محاكاة", icon: "🛩️", hue: 180 },
    ],
  },
  {
    title: "لك أنت",
    cats: [
      { id: "arabic", label: "تدعم العربي", icon: "🇸🇦", hue: 140, hint: "واجهة أو ترجمة عربية" },
      { id: "free", label: "مجانية للعب", icon: "🆓", hue: 160 },
      { id: "epic_free", label: "مجاني في Epic", icon: "🎁", hue: 270, hint: "تاخذها مجاناً من داخل Rallyport" },
      { id: "wishlist", label: "قائمة أمنياتي", icon: "💜", hue: 290 },
    ],
  },
];
const ALL = GROUPS.flatMap((g) => g.cats);
/** Rows on the store home. */
const HOME = ["most_played", "specials", "souls", "aaa", "arabic", "indie"];

function useCategory(id: string, wishIds: number[]) {
  const [items, setItems] = useState<StoreItem[] | null>(null);
  const wishKey = wishIds.join(",");
  useEffect(() => {
    setItems(null);
    let p: Promise<StoreItem[]>;
    if (id === "coming_soon") p = api.storeFeatured().then((f) => f.coming_soon ?? []);
    else if (id === "wishlist") p = api.wishlistPrices(wishIds);
    else if (id === "epic_free") p = Promise.resolve([]);
    else p = api.storeCategory(id);
    p.then(setItems).catch(() => setItems([]));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, wishKey]);
  return items;
}

export default function StorePage({ store, nav }: { store: Store; nav: Nav }) {
  const [cat, setCat] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [results, setResults] = useState<StoreItem[] | null>(null);
  useEffect(() => {
    if (!q.trim()) return setResults(null);
    const t = setTimeout(() => api.storeSearch(q).then(setResults).catch(() => setResults([])), 350);
    return () => clearTimeout(t);
  }, [q]);

  const owned = new Set(store.lib.games.filter((g) => g.platform === "steam").map((g) => g.appId));
  const open = (it: StoreItem) => nav.go({ page: "game", appId: it.appId, title: it.name });
  const current = ALL.find((c) => c.id === cat);

  return (
    <section>
      <div className="topbar">
        <label className="search glass">
          <Icon name="search" size={19} />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="ابحث في متجر ستيم" />
        </label>
      </div>

      {results ? (
        <>
          <h1 className="page-title">نتائج البحث</h1>
          <Grid items={results} owned={owned} onOpen={open} />
          {results.length === 0 && <p className="lead">ما فيه نتائج.</p>}
        </>
      ) : current ? (
        <>
          <div className="cat-head">
            <button className="icon-btn glass" onClick={() => setCat(null)} title="كل التصنيفات"><Icon name="back" /></button>
            <h1 className="page-title"><span className="cat-ico">{current.icon}</span> {current.label}</h1>
            {current.hint && <span className="hint">{current.hint}</span>}
          </div>
          {current.id === "epic_free" ? <FreeGames /> : <CategoryGrid cat={current} store={store} owned={owned} onOpen={open} />}
        </>
      ) : (
        <>
          <h1 className="page-title">المتجر</h1>
          {GROUPS.map((g) => (
            <div key={g.title} className="cat-group">
              <h3 className="cat-title">{g.title}</h3>
              <div className="cat-tiles">
                {g.cats.map((c) => (
                  <button key={c.id} className="cat-tile glass" style={{ "--h": c.hue } as React.CSSProperties} onClick={() => setCat(c.id)}>
                    <span className="cat-ico">{c.icon}</span>
                    <b>{c.label}</b>
                  </button>
                ))}
              </div>
            </div>
          ))}
          {HOME.map((id) => (
            <Row key={id} cat={ALL.find((c) => c.id === id)!} store={store} owned={owned} onOpen={open} onMore={() => setCat(id)} />
          ))}
        </>
      )}
    </section>
  );
}

function Row({ cat, store, owned, onOpen, onMore }: { cat: Cat; store: Store; owned: Set<string>; onOpen: (i: StoreItem) => void; onMore: () => void }) {
  const items = useCategory(cat.id, store.settings.wishlist.map((w) => w.appId));
  if (items && items.length === 0) return null;
  return (
    <div className="store-row">
      <div className="row-head">
        <h2 className="section-title"><span className="cat-ico">{cat.icon}</span> {cat.label}</h2>
        <button className="more-btn" onClick={onMore}>عرض الكل <Icon name="back" size={14} /></button>
      </div>
      <div className="row-scroll">
        {!items && <div className="loading glass"><span className="spinner" /> جاري التحميل…</div>}
        {items?.slice(0, 12).map((it) => <Card key={it.appId} item={it} owned={owned.has(String(it.appId))} onOpen={() => onOpen(it)} />)}
      </div>
    </div>
  );
}

function CategoryGrid({ cat, store, owned, onOpen }: { cat: Cat; store: Store; owned: Set<string>; onOpen: (i: StoreItem) => void }) {
  const wish = store.settings.wishlist;
  const items = useCategory(cat.id, wish.map((w) => w.appId));
  if (!items) return <div className="loading glass"><span className="spinner" /> جاري التحميل…</div>;
  // Wishlist prices come without names/images: take them from the saved list.
  const list = cat.id === "wishlist" ? wish.map((w) => ({ discount: 0, ...items.find((p) => p.appId === w.appId), appId: w.appId, name: w.name, image: w.image })) : items;
  if (!list.length)
    return <p className="lead">{cat.id === "wishlist" ? "قائمتك فاضية. افتح صفحة أي لعبة من المتجر واضغط «أضف لقائمة الأمنيات»، وRallyport يعلمك إذا نزل سعرها." : "ما قدرنا نجيب هالتصنيف الحين."}</p>;
  return <Grid items={list} owned={owned} onOpen={onOpen} ranked={cat.id === "most_played"} />;
}

function Grid({ items, owned, onOpen, ranked }: { items: StoreItem[]; owned: Set<string>; onOpen: (i: StoreItem) => void; ranked?: boolean }) {
  return (
    <div className="store-grid">
      {items.map((it, i) => (
        <Card key={it.appId} item={it} rank={ranked ? i + 1 : undefined} owned={owned.has(String(it.appId))} onOpen={() => onOpen(it)} delay={i} />
      ))}
    </div>
  );
}

function Card({ item, owned, onOpen, rank, delay = 0 }: { item: StoreItem; owned: boolean; onOpen: () => void; rank?: number; delay?: number }) {
  return (
    <button className="store-card glass" style={{ animationDelay: `${Math.min(delay, 20) * 25}ms` }} onClick={onOpen}>
      <span className="sc-img">
        <img src={item.image} alt="" loading="lazy" />
        {rank && <span className="rank">#{rank}</span>}
        {item.players != null && <span className="live"><span className="live-dot" />{num(item.players)} يلعبون</span>}
      </span>
      <b className="en">{item.name}</b>
      <Price item={item} owned={owned} />
    </button>
  );
}

function FreeGames() {
  const [games, setGames] = useState<FreeGame[] | null>(null);
  useEffect(() => {
    api.freeGames().then(setGames).catch(() => setGames([]));
  }, []);
  if (!games) return <div className="loading glass"><span className="spinner" /> جاري جلب الألعاب المجانية…</div>;
  if (!games.length) return <p className="lead">ما قدرنا نجيب ألعاب Epic المجانية الحين.</p>;
  const date = (iso: string) => (iso ? new Date(iso).toLocaleDateString("ar-SA", { day: "numeric", month: "long" }) : "");
  return (
    <>
      <p className="lead">اضغط على اللعبة وخذها من صفحة Epic داخل Rallyport (تسجّل دخولك مرة وحدة). بعدها تطلع في مكتبتك وتثبّتها من هنا.</p>
      <div className="store-grid">
        {games.map((g) => (
          <button key={g.id} className="store-card glass" onClick={() => api.openEpic(g.url).catch(() => api.openExternal(g.url))}>
            <span className="sc-img">{g.image && <img src={g.image} alt="" loading="lazy" />}</span>
            <b className="en">{g.title}</b>
            <span className="price">
              {g.when === "now" ? <span className="off-badge">مجانية</span> : "قريباً"} {g.when === "now" ? `لين ${date(g.ends)}` : `من ${date(g.ends)}`}
            </span>
          </button>
        ))}
      </div>
    </>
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
