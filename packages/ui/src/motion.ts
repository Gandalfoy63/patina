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
