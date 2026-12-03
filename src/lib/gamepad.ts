import { useEffect } from "react";

/**
 * Full controller support (Xbox / PlayStation, standard mapping), from opening the app to closing it.
 *
 * D-pad / left stick  move between everything on screen (spatial navigation)
 * A                   press (on a dropdown: next option)
 * B                   back / close the open dialog / leave a text box
 * X                   play the focused game (its ▶ button)
 * Y                   search
 * LB / RB             previous / next section of the sidebar
 * Right stick         scroll
 * View                fullscreen on/off
 * Menu                library
 *
 * An element with `data-pad-trap` (a dialog) keeps the focus inside it while it is open.
 */
const FOCUSABLE = 'button:not([disabled]), a[href], input:not([type=hidden]):not([hidden]), select, textarea, [tabindex]:not([tabindex="-1"])';
type Dir = "up" | "down" | "left" | "right";

function visible(el: HTMLElement) {
  if (el.closest("[hidden], [aria-hidden=true]")) return false;
  const r = el.getBoundingClientRect();
  return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== "hidden";
}

function candidates(): HTMLElement[] {
  const traps = [...document.querySelectorAll<HTMLElement>("[data-pad-trap]")].filter(visible);
  const root: ParentNode = traps[traps.length - 1] ?? document;
  return [...root.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => visible(el) && !(el instanceof HTMLLabelElement && !el.tabIndex));
}

/** Nearest element in a direction: distance along it, plus sideways offset weighted double. */
function nearest(from: HTMLElement, dir: Dir, all: HTMLElement[]) {
  const a = from.getBoundingClientRect();
  const ax = a.left + a.width / 2;
  const ay = a.top + a.height / 2;
  let best: HTMLElement | undefined;
  let score = Infinity;
  for (const el of all) {
    if (el === from || el.contains(from) || from.contains(el)) continue;
    const b = el.getBoundingClientRect();
    const bx = b.left + b.width / 2;
    const by = b.top + b.height / 2;
    const along = dir === "up" ? a.top - b.bottom : dir === "down" ? b.top - a.bottom : dir === "left" ? a.left - b.right : b.left - a.right;
    const center = dir === "up" ? ay - by : dir === "down" ? by - ay : dir === "left" ? ax - bx : bx - ax;
    if (center <= 4 || along < -Math.min(a.height, a.width) / 2) continue;
    const side = dir === "up" || dir === "down" ? Math.abs(bx - ax) : Math.abs(by - ay);
    const s = Math.max(along, 0) + side * 2;
    if (s < score) {
      score = s;
      best = el;
    }
  }
  return best;
}

function focus(el: HTMLElement) {
  el.focus({ preventScroll: true });
  el.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
}

function move(dir: Dir) {
  const all = candidates();
  const cur = document.activeElement as HTMLElement | null;
  const inside = cur && cur !== document.body && all.includes(cur);
  if (!inside) {
    // Start inside the page content (or the open dialog), not the sidebar.
    const first = all.find((el) => el.closest("[data-pad-trap]") || el.closest(".main")) ?? all[0];
    if (first) focus(first);
    return;
  }
  const next = nearest(cur, dir, all);
  if (next) focus(next);
  else if (dir === "up" || dir === "down") scroll(dir === "down" ? 300 : -300);
}

function scroll(dy: number) {
  document.querySelector(".main")?.scrollBy({ top: dy, behavior: "smooth" });
}

function key(k: string, opts: KeyboardEventInit = {}) {
  window.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, ...opts }));
}

function press() {
  const el = document.activeElement as HTMLElement | null;
  if (!el || el === document.body) return move("down");
  if (el instanceof HTMLSelectElement) {
    // Native dropdowns can't be opened from a controller: A picks the next option.
    const next = (el.selectedIndex + 1) % el.options.length;
    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")?.set?.call(el, el.options[next].value);
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return;
  }
  if (el instanceof HTMLInputElement && el.type !== "checkbox" && el.type !== "file") return el.select();
  el.click();
}

function back() {
  const el = document.activeElement as HTMLElement | null;
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) return el.blur();
  const trap = [...document.querySelectorAll<HTMLElement>("[data-pad-trap]")].filter(visible).pop();
  if (trap) return trap.dispatchEvent(new CustomEvent("pad-close", { bubbles: true }));
  key("ArrowRight", { altKey: true }); // App: Alt+→ = back (RTL)
}

function play() {
  const el = document.activeElement as HTMLElement | null;
  const btn = el?.closest(".gc")?.querySelector<HTMLButtonElement>(".pb") ?? document.querySelector<HTMLButtonElement>(".main .play:not([disabled])");
  btn?.click();
}

function section(step: number) {
  const items = [...document.querySelectorAll<HTMLButtonElement>(".sidebar .nav-item")];
  const at = items.findIndex((b) => b.classList.contains("on"));
  const next = items[(at + step + items.length) % items.length];
  next?.click();
  setTimeout(() => move("down"), 120);
}

const REPEAT_FIRST = 380;
const REPEAT_NEXT = 110;

export function useGamepad() {
  useEffect(() => {
    let raf = 0;
    const held = new Map<string, number>(); // control -> next time it fires
    const fire = (id: string, down: boolean, now: number, action: () => void, repeat = false) => {
      if (!down) return held.delete(id);
      const at = held.get(id);
      if (at === undefined) {
        held.set(id, now + REPEAT_FIRST);
        document.body.classList.add("pad");
        action();
      } else if (repeat && now >= at) {
        held.set(id, now + REPEAT_NEXT);
        action();
      }
    };
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      if (!document.hasFocus()) return;
      for (const gp of navigator.getGamepads?.() ?? []) {
        if (!gp) continue;
        const b = (i: number) => !!gp.buttons[i]?.pressed;
        const [lx = 0, ly = 0, , ry = 0] = gp.axes;
        fire(`${gp.index}up`, b(12) || ly < -0.6, now, () => move("up"), true);
        fire(`${gp.index}down`, b(13) || ly > 0.6, now, () => move("down"), true);
        fire(`${gp.index}left`, b(14) || lx < -0.6, now, () => move("left"), true);
        fire(`${gp.index}right`, b(15) || lx > 0.6, now, () => move("right"), true);
        fire(`${gp.index}a`, b(0), now, press);
        fire(`${gp.index}b`, b(1), now, back);
        fire(`${gp.index}x`, b(2), now, play);
        fire(`${gp.index}y`, b(3), now, () => document.querySelector<HTMLInputElement>(".main .search input")?.focus());
        fire(`${gp.index}lb`, b(4), now, () => section(-1));
        fire(`${gp.index}rb`, b(5), now, () => section(1));
        fire(`${gp.index}view`, b(8), now, () => key("F11"));
        fire(`${gp.index}menu`, b(9), now, () => document.querySelector<HTMLButtonElement>(".sidebar .nav-item")?.click());
        if (Math.abs(ry) > 0.25) scroll(ry * 40);
      }
    };
    raf = requestAnimationFrame(loop);
    const mouse = () => document.body.classList.remove("pad");
    window.addEventListener("mousemove", mouse);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("mousemove", mouse);
    };
  }, []);
}
