import { PLATFORMS, num } from "../lib/platforms";
import type { Store } from "../lib/useLibrary";
import { ownedCount, primaryOf, ruleName } from "../lib/accounts";

export default function Platforms({ store }: { store: Store }) {
  const { lib, settings } = store;
  const steamAccounts = lib.accounts.filter((a) => a.platform === "steam");
  const primaryId = primaryOf(settings, steamAccounts, lib.games);
  /** Rules that block this account, as readable names. */
  const blockedIn = (id: string) =>
    Object.entries(settings.blockedAccounts).filter(([, ids]) => ids.includes(id)).map(([k]) => ruleName(k, lib.games));

  return (
    <section>
      <h1 className="page-title">المنصات والحسابات</h1>
      <p className="lead">Rallyport تكتشف المنصات المثبتة على جهازك تلقائياً وتجمع ألعابها في مكتبة وحدة.</p>

      <div className="lg">
        {lib.platforms.map((p) => (
          <div key={p.id} className="lc glass">
            <div className="lc-h">
              <div className="lo" style={{ background: PLATFORMS[p.id].bg, color: PLATFORMS[p.id].fg }}>{PLATFORMS[p.id].short}</div>
              <div>
                <h3>{PLATFORMS[p.id].name}</h3>
                <div className={`status ${p.detected ? "ok" : "off"}`}>
                  <span className="dot" />
                  {p.detected ? "متصلة" : "غير مثبتة"}
                </div>
              </div>
            </div>
            {p.installPath && <div className="path">{p.installPath}</div>}
            <div className="n">
              {num(p.gameCount)} <small>لعبة</small>
            </div>
          </div>
        ))}
      </div>

      <h2 className="section-title">حساباتك في ستيم</h2>
      <p className="lead">
        Rallyport لقت هذي الحسابات على جهازك بنفسها، وتعرف وش يملك كل حساب. لما تشغّل لعبة تبدّل للحساب اللي يملكها تلقائياً، بدون كلمة مرور.
      </p>
      <div className="accounts">
        {steamAccounts.map((a) => {
          const blocked = blockedIn(a.id);
          return (
            <div key={a.id} className="acc glass">
              {a.avatar ? <img className="av" src={a.avatar} alt="" /> : <div className="av">{a.displayName.slice(0, 1).toUpperCase()}</div>}
              <div className="acc-info">
                <b>
                  <span className="en">{a.displayName}</span>
                  {a.active && <span className="tag ok">مسجّل الآن</span>}
                  {primaryId === a.id && steamAccounts.length > 1 && <span className="tag primary">الأساسي</span>}
                  {!!a.gameBans && <span className="tag warn" title="ستيم يقول إن على الحساب حظر في لعبة. افتح صفحة اللعبة واختر «لا تشغّلها على هذا الحساب».">عليه حظر لعبة</span>}
                </b>
                <small>
                  يملك {num(ownedCount(lib.games, a.id))} لعبة
                  {blocked.length > 0 && <> · ممنوع في: {blocked.join("، ")}</>}
                </small>
              </div>
            </div>
          );
        })}
        {steamAccounts.length === 0 && <p className="lead">ما لقينا حسابات ستيم على الجهاز. سجّل دخولك في ستيم مرة وحدة بخيار «تذكرني».</p>}
      </div>
      {steamAccounts.length > 1 && (
        <div className="notice">
          💡 تبي لعبة ما تشتغل أبداً على حساب معيّن (مثلاً محظور فيها)؟ افتح صفحة اللعبة ← «حساب التشغيل».
          {!settings.steamApiKey && " ولو تبي Rallyport تعرف كل ألعاب حساباتك حتى غير المثبتة، أضف مفتاح Steam Web API من الإعدادات."}
        </div>
      )}
    </section>
  );
}
