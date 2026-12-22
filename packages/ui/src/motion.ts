/**
 * Reduced motion: the system setting, or Patina's own "Reduce motion",
 * which sets `data-motion="reduce"` on <html>. CSS already jumps every
 * animation to its end (tokens.css); scripts that wait for an animation
 * use these so they do not wait for nothing.
 */
export function isMotionReduced(): boolean {
  if (typeof document === "undefined") return false;
  if (document.documentElement.dataset.motion === "reduce") return true;
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** The curves of motion.css, for scripts: they cannot read custom properties. */
export const EASE_OUT_SOFT = "cubic-bezier(0.16, 1, 0.3, 1)";
export const EASE_SPRING = "cubic-bezier(0.34, 1.4, 0.64, 1)";
/** Something that slides to another place: a row, a selection mark. */
export const GLIDE_MS = 260;
/** An item that joins a list: `--motion-enter` in motion.css. */
export const ARRIVE_MS = 360;
/** Something that goes away: `--motion-leave` in motion.css. */
export const LEAVE_MS = 160;

/** Resolves after `ms`, or at once when motion is reduced. */
export function waitForMotion(ms: number): Promise<void> {
  if (isMotionReduced() || ms <= 0) return Promise.resolve();
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

/** Sets or clears Patina's own reduced motion on the document. */
export function setMotionReduced(isReduced: boolean): void {
  if (isReduced) document.documentElement.dataset.motion = "reduce";
  else delete document.documentElement.dataset.motion;
}

const IMAGE_FADE_MS = 220;

/**
 * Fades every image in the first time it loads, instead of letting it snap
 * into place. One listener for the whole document, so no component has to ask
 * for it. An image already seen shows at once: lists that mount rows while
 * scrolling must not blink. `data-still-images` on an ancestor opts out.
 */
export function installImageFade(): void {
  const seen = new Set<string>();
  document.addEventListener(
    "load",
    ({ target }) => {
      if (!(target instanceof HTMLImageElement) || seen.has(target.currentSrc)) return;
      seen.add(target.currentSrc);
      if (isMotionReduced() || target.closest("[data-still-images]")) return;
      // No end frame: it fades to whatever opacity the image has of its own.
      target.animate([{ opacity: 0 }, {}], { duration: IMAGE_FADE_MS, easing: "ease-out" });
    },
    // Load events do not bubble, but they can be captured.
    { capture: true },
  );
}
