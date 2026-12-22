import { EASE_OUT_SOFT, GLIDE_MS } from "./motion";

export type Place = { x: number; y: number };
/** A slide that is running, and how far from its end it started. */
export type Flight = Place & { animation: Animation };

/** The top of an element within `root`, at its middle or its left edge. Offsets ignore transforms, so a running slide does not count. */
export function placeWithin(
  element: HTMLElement,
  root: HTMLElement,
  anchor: "middle" | "left" = "middle",
): Place {
  let x = anchor === "middle" ? element.offsetWidth / 2 : 0;
  let y = 0;
  let current: HTMLElement | null = element;
  while (current && current !== root) {
    x += current.offsetLeft;
    y += current.offsetTop;
    current = current.offsetParent instanceof HTMLElement ? current.offsetParent : null;
  }
  return { x, y };
}

/** Where the eye sees something whose slide to `place` may still be running. */
export function seenAt(place: Place, flight: Flight | undefined): Place {
  const progress = flight?.animation.effect?.getComputedTiming().progress;
  if (!flight || progress === null || progress === undefined) return place;
  return {
    x: place.x + flight.x * (1 - progress),
    y: place.y + flight.y * (1 - progress),
  };
}

/**
 * Moves an element from where it was to where it now is, going on from a slide
 * still running. Undefined when it did not move.
 */
export function glideFrom(
  element: HTMLElement,
  from: Place,
  to: Place,
  running?: Flight,
): Flight | undefined {
  const seen = seenAt(from, running);
  const x = seen.x - to.x;
  const y = seen.y - to.y;
  running?.animation.cancel();
  if (Math.abs(x) < 1 && Math.abs(y) < 1) return undefined;
  const animation = element.animate([{ transform: `translate(${x}px, ${y}px)` }, {}], {
    duration: GLIDE_MS,
    easing: EASE_OUT_SOFT,
  });
  return { animation, x, y };
}
