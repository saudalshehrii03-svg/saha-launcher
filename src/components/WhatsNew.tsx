import { useEffect, useRef, useState } from "react";
import { api } from "../lib/api";
import { CHANGELOG } from "../lib/changelog";
import { Icon } from "./ui";

const KEY = "rallyport.seenVersion";

/** After an update: a card with the new version's changes, shown once. */
export default function WhatsNew() {
  const [version, setVersion] = useState<string | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    api
      .appInfo()
      .then(({ version: v }) => {
        const seen = localStorage.getItem(KEY);
        // Users coming from v0.2 have other saved keys but no seen version yet.
        const existing = seen !== null || localStorage.length > 0;
        localStorage.setItem(KEY, v);
        // First run ever: nothing to announce. Otherwise announce a newer version.
        if (existing && seen !== v) setVersion(v);
      })
      .catch(() => {});
  }, []);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.querySelector<HTMLButtonElement>(".play")?.focus();
    const close = () => setVersion(null);
    el.addEventListener("pad-close", close);
    return () => el.removeEventListener("pad-close", close);
  }, [version]);
  if (!version) return null;
  const notes = CHANGELOG.find((c) => c.version === version)?.items ?? [];
  return (
    <div className="modal-back" onClick={() => setVersion(null)}>
      <div className="modal glass whats-new" data-pad-trap ref={ref} onClick={(e) => e.stopPropagation()}>
        <span className="wn-badge"><Icon name="sparkle" size={18} /> تم التحديث</span>
        <h3>Rallyport <span className="en">{version}</span></h3>
        {notes.length > 0 ? (
          <ul>{notes.map((n) => <li key={n}>{n}</li>)}</ul>
        ) : (
          <p className="hint">تحسينات وإصلاحات.</p>
        )}
        <div className="row">
          <button className="play" onClick={() => setVersion(null)}>يلا نلعب</button>
        </div>
      </div>
    </div>
  );
}
