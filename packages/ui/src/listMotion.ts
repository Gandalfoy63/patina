import { fadeOutItem } from "./ghost";
import { ARRIVE_MS, EASE_OUT_SOFT, GLIDE_MS, isMotionReduced } from "./motion";

const STAGGER_MS = 35;
/** Past this the wait would show: the rest arrive together. */
const MAX_STAGGER_STEPS = 7;
const MAX_RISING = 24;
const MAX_LEAVING = 6;

type Place = { left: number; top: number; width: number; height: number };

type Follow = {
  /** `none` leaves newcomers to the page's own entrance, `later` moves only those after the first. */
  arrivals: "none" | "later" | "all";
  /** Which removed children fade out where they were. */
  leaves: (child: HTMLElement) => boolean;
};

/**
 * Children slide to their new place when one is added, removed, reordered or
 * grows, whatever caused it. Places are read once per change, between React's
 * update and the next paint, never while something moves.
 */
function follow(container: HTMLElement, { arrivals, leaves }: Follow): () => void {
  let places: Map<HTMLElement, Place> | null = null;
  let width = 0;
  const glides = new WeakMap<HTMLElement, Animation>();

  const update = (removed: HTMLElement[]) => {
    const previous = places;
    const isResized = container.clientWidth !== width;
    width = container.clientWidth;
    places = measure(container);
    if (isMotionReduced() || document.hidden) return;
    const box = container.getBoundingClientRect();
    const origin = { left: box.left - container.scrollLeft, top: box.top - container.scrollTop };
    const isSeen = (place: Place) =>
      origin.top + place.top < window.innerHeight &&
      origin.top + place.top + place.height > 0 &&
      origin.left + place.left < window.innerWidth &&
      origin.left + place.left + place.width > 0;

    const newcomers: HTMLElement[] = [];
    const moves: { child: HTMLElement; left: number; top: number }[] = [];
    for (const [child, place] of places) {
      const old = previous?.get(child);
      if (!old) {
        if (isSeen(place) && child.dataset.ownEntrance === undefined) newcomers.push(child);
        continue;
      }
      const left = old.left - place.left;
      const top = old.top - place.top;
      const isMoved = left !== 0 || top !== 0;
      const isFar = Math.abs(top) > window.innerHeight;
      // Resizing the window moves everything at once: that must stay under the pointer.
      if (!isMoved || isFar || isResized || !(isSeen(old) || isSeen(place))) continue;
      const glide = glides.get(child);
      const start =
        glide?.playState === "running" ? new DOMMatrix(getComputedStyle(child).transform) : null;
      moves.push({ child, left: left + (start?.e ?? 0), top: top + (start?.f ?? 0) });
    }

    for (const { child, left, top } of moves) {
      glides.get(child)?.cancel();
      // The row the user is moving passes over the one it trades places with.
      const layer = child.contains(document.activeElement) ? { zIndex: 1 } : {};
      const glide = child.animate(
        [
          { transform: `translate(${left}px, ${top}px)`, ...layer },
          { transform: "none", ...layer },
        ],
        { duration: GLIDE_MS, easing: EASE_OUT_SOFT },
      );
      glides.set(child, glide);
    }
    if (arrivals === "all" || (arrivals === "later" && previous)) rise(newcomers);
    if (!previous) return;
    const leavers = removed.filter((child) => !child.isConnected && leaves(child));
    for (const child of leavers.slice(0, MAX_LEAVING)) {
      const place = previous.get(child);
      if (!place || !isSeen(place)) continue;
      // A copy: React may still hold the node it removed.
      fadeOutItem(child.cloneNode(true) as HTMLElement, container, {
        ...place,
        left: origin.left + place.left,
        top: origin.top + place.top,
      });
    }
  };

  const sizes = new ResizeObserver(() => update([]));
  sizes.observe(container);
  const children = new MutationObserver((records) =>
    update(
      records
        .flatMap((record) => [...record.removedNodes])
        .filter((node): node is HTMLElement => node instanceof HTMLElement),
    ),
  );
  children.observe(container, { childList: true });
  return () => {
    sizes.disconnect();
    children.disconnect();
  };
}

/** Layout positions, which running transforms do not change. */
function measure(container: HTMLElement): Map<HTMLElement, Place> {
  const places = new Map<HTMLElement, Place>();
  for (const child of container.children) {
    if (!(child instanceof HTMLElement) || child instanceof HTMLDialogElement) continue;
    const isInside = child.offsetParent === container;
    places.set(child, {
      left: child.offsetLeft - (isInside ? 0 : container.offsetLeft),
      top: child.offsetTop - (isInside ? 0 : container.offsetTop),
      width: child.offsetWidth,
      height: child.offsetHeight,
    });
  }
  return places;
}

function rise(newcomers: HTMLElement[]): void {
  newcomers.slice(0, MAX_RISING).forEach((child, index) => {
    // Instead of a shared entrance such as .list-in, which would play twice and end later.
    child.style.animation = "none";
    child.animate([{ opacity: 0, transform: "translateY(12px)" }, {}], {
      duration: ARRIVE_MS,
      delay: Math.min(index, MAX_STAGGER_STEPS) * STAGGER_MS,
      easing: EASE_OUT_SOFT,
      fill: "backwards",
    });
  });
}

/**
 * `ref` for a page's root: its sections slide when one comes, goes or grows.
 * Newcomers rise through `data-page`; `data-leaves` on a section fades it out.
 */
export function glideSections(container: HTMLElement | null): (() => void) | undefined {
  if (!container) return undefined;
  return follow(container, {
    arrivals: "none",
    leaves: (child) => child.dataset.leaves !== undefined,
  });
}

/** `ref` for a list that arrives with its section: later items rise in, the others make room. */
export function glideList(container: HTMLElement | null): (() => void) | undefined {
  if (!container) return undefined;
  return follow(container, { arrivals: "later", leaves: () => true });
}

/** `ref` for a list too deep for `data-page` to reach: its first items rise in too. */
export function arriveList(container: HTMLElement | null): (() => void) | undefined {
  if (!container) return undefined;
  return follow(container, { arrivals: "all", leaves: () => true });
}
