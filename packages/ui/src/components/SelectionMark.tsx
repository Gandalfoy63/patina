import { useLayoutEffect, useRef } from "react";
import { type Flight, glideFrom, type Place, placeWithin, seenAt } from "../glide";
import { isMotionReduced } from "../motion";

const APPEAR_MS = 160;
/** The icon's knock starts as the mark comes to rest, and both end together. */
const KNOCK_DELAY_MS = 60;
const KNOCK_MS = 190;
const KNOCK_PX = 3;

/** Left by the mark that goes, for the one that comes in the same update. */
const handovers = new WeakMap<Element, Place>();
/** Lists that have had a mark: a first mark arrives with its list, a later one fades in. */
const marked = new WeakSet<Element>();

/** The icon takes a small knock in the direction of travel, like a cartridge that seats. */
function knock(icon: Element | null | undefined, axis: "x" | "y", direction: number) {
  const shift = (distance: number) => ({
    transform: axis === "x" ? `translateX(${distance}px)` : `translateY(${distance}px)`,
  });
  icon?.animate(
    [
      shift(0),
      { ...shift(direction * KNOCK_PX), offset: 0.35 },
      { ...shift(-direction), offset: 0.7 },
      shift(0),
    ],
    { delay: KNOCK_DELAY_MS, duration: KNOCK_MS, easing: "ease-out" },
  );
}

/**
 * The background of the selected item. Rendered inside the selected item only,
 * it starts from the item selected before, so one mark seems to slide between
 * them. An icon marked `data-nav-icon` beside it takes the knock.
 *
 * The list carries `data-selection-track` and is `relative isolate`; the item
 * is `relative` without a z-index, so the mark passes under every label.
 */
export function SelectionMark({
  axis = "y",
  followsItem = false,
  className = "inset-0 -z-10 rounded-md bg-surface-raised",
}: {
  axis?: "x" | "y";
  /** Slides too when its item moves. Not for lists that slide their items whole. */
  followsItem?: boolean;
  className?: string;
}) {
  const ref = useRef<HTMLSpanElement>(null);
  const trackRef = useRef<HTMLElement | null>(null);
  const rest = useRef<Place | null>(null);
  const flight = useRef<Flight | undefined>(undefined);

  // After every render: the place must be the one last seen when the mark is handed over.
  useLayoutEffect(() => {
    const mark = ref.current;
    const track = mark?.closest<HTMLElement>("[data-selection-track]");
    if (!mark || !track) return;
    trackRef.current = track;
    const place = placeWithin(mark, track);
    const last = rest.current;
    rest.current = place;
    if (last) {
      if (followsItem && !isMotionReduced()) {
        const next = last[axis] === place[axis] ? undefined : along(axis, last, place);
        if (next) flight.current = glideFrom(mark, next, place, flight.current);
      }
      return;
    }

    const isFirst = !marked.has(track);
    marked.add(track);
    const from = handovers.get(track);
    handovers.delete(track);
    if (isFirst || isMotionReduced()) return;
    const room = axis === "x" ? track.clientWidth : track.clientHeight;
    if (!from || Math.abs(from[axis] - place[axis]) > room) {
      mark.animate([{ opacity: 0 }, {}], { duration: APPEAR_MS, easing: "ease-out" });
      return;
    }
    flight.current = glideFrom(mark, along(axis, from, place), place);
    if (!flight.current) return;
    const icon = mark.parentElement?.querySelector("[data-nav-icon]");
    knock(icon, axis, Math.sign(-flight.current[axis]));
  });

  useLayoutEffect(
    () => () => {
      const track = trackRef.current;
      if (!track || !rest.current) return;
      handovers.set(track, seenAt(rest.current, flight.current));
      // The next mark mounts in this same update. After it, the place is out of date.
      queueMicrotask(() => handovers.delete(track));
    },
    [],
  );

  return <span ref={ref} aria-hidden className={`absolute ${className}`} />;
}

/** Only along the list: resizing the window may have moved everything the other way. */
function along(axis: "x" | "y", from: Place, to: Place): Place {
  return axis === "x" ? { x: from.x, y: to.y } : { x: to.x, y: from.y };
}
