import { useEffect, useRef, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { Icon } from "./ui";

/** Checks GitHub Releases; null when offline / dev build. */
export async function checkForUpdate(): Promise<Update | null> {
  try {
    return await check();
  } catch {
    return null;
  }
}

export async function installUpdate(u: Update, onProgress?: (pct: number) => void) {
  await download(u, onProgress);
  await u.install();
  await relaunch();
}

async function download(u: Update, onProgress?: (pct: number) => void) {
  let total = 0;
  let got = 0;
  await u.download((e) => {
    if (e.event === "Started") total = e.data.contentLength ?? 0;
    if (e.event === "Progress") {
      got += e.data.chunkLength;
      if (total) onProgress?.(Math.round((got / total) * 100));
    }
  });
}

const CHECK_EVERY = 60 * 60 * 1000;
const COUNTDOWN = 15;

/**
 * Automatic updates, bottom-left: when online, a new version downloads by itself,
 * then installs and restarts after a short countdown (never while a game is running).
 * After the restart, WhatsNew shows what changed.
 */
export default function UpdateBanner({ playing }: { playing: boolean }) {
  const [update, setUpdate] = useState<Update | null>(null);
  const [pct, setPct] = useState<number | null>(null);
  const [ready, setReady] = useState(false);
  const [left, setLeft] = useState(COUNTDOWN);
  const [err, setErr] = useState("");
  const busy = useRef(false);

  useEffect(() => {
    const run = async () => {
      if (busy.current || !navigator.onLine) return;
      const u = await checkForUpdate();
      if (!u) return;
      busy.current = true;
      setUpdate(u);
      setPct(0);
      try {
        await download(u, setPct);
        setReady(true);
      } catch (e) {
        setErr(String(e));
        busy.current = false; // try again next round
      }
    };
    run();
    const t = setInterval(run, CHECK_EVERY);
    window.addEventListener("online", run);
    return () => {
      clearInterval(t);
      window.removeEventListener("online", run);
    };
  }, []);

  const installNow = async () => {
    if (!update) return;
    try {
      await update.install();
      await relaunch();
    } catch (e) {
      setErr(String(e));
    }
  };

  // Countdown once downloaded; paused while a game is running.
  useEffect(() => {
    if (!ready || playing) return;
    if (left <= 0) {
      installNow();
      return;
    }
    const t = setTimeout(() => setLeft((n) => n - 1), 1000);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready, playing, left]);

  if (!update) return null;
  const status = err
    ? err
    : !ready
      ? `جاري تنزيل التحديث… ${pct ?? 0}%`
      : playing
        ? "جاهز. بيتركّب أول ما تقفل اللعبة."
        : `جاهز. Rallyport يعيد التشغيل بعد ${left} ثانية.`;
  return (
    <div className="update glass">
      <Icon name="sparkle" />
      <div>
        <b>تحديث جديد · {update.version}</b>
        <small>{status}</small>
        {!ready && !err && <span className="upd-bar"><i style={{ width: `${pct ?? 0}%` }} /></span>}
      </div>
      {ready && (
        <button className="play small" onClick={installNow}>
          حدّث الحين
        </button>
      )}
    </div>
  );
}
