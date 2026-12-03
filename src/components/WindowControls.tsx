import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Icon } from "./ui";
import { toggleFullscreen } from "../App";

/** Frameless window: minimize / fullscreen / close at the top-left, no title bar. */
export default function WindowControls() {
  const [full, setFull] = useState(true);
  useEffect(() => {
    const w = getCurrentWindow();
    const sync = () => w.isFullscreen().then(setFull).catch(() => {});
    sync();
    const un = w.onResized(sync);
    return () => {
      un.then((f) => f()).catch(() => {});
    };
  }, []);
  const w = () => getCurrentWindow();
  return (
    <>
      {!full && <div className="drag-strip" data-tauri-drag-region />}
      <div className="win-ctl glass" dir="ltr">
        <button className="wc close" onClick={() => w().close()} title="إغلاق"><Icon name="x" size={14} /></button>
        <button className="wc" onClick={() => toggleFullscreen().catch(() => {})} title={full ? "تصغير النافذة (Esc)" : "ملء الشاشة (F11)"}>
          <Icon name={full ? "restore" : "fullscreen"} size={14} />
        </button>
        <button className="wc" onClick={() => w().minimize()} title="تصغير"><Icon name="minimize" size={14} /></button>
      </div>
    </>
  );
}
