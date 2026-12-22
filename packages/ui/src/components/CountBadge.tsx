import { useEffect, useRef, useState } from "react";
import { cx } from "../cx";
import { isMotionReduced, LEAVE_MS } from "../motion";

const BUMP_MS = 240;

/** Keeps the last value a moment after it is gone, so it can leave. On a timer: it cannot get stuck. */
export function usePresence<T>(value: T | null): { shown: T | null; isLeaving: boolean } {
  const isPresent = value !== null;
  const [isMounted, setIsMounted] = useState(isPresent);
  const last = useRef(value);
  if (isPresent && !isMounted) setIsMounted(true);
  useEffect(() => {
    if (value !== null) last.current = value;
  });
  useEffect(() => {
    if (isPresent || !isMounted) return;
    const timer = window.setTimeout(() => setIsMounted(false), isMotionReduced() ? 0 : LEAVE_MS);
    return () => window.clearTimeout(timer);
  }, [isPresent, isMounted]);
  if (isPresent) return { shown: value, isLeaving: false };
  return { shown: isMounted ? last.current : null, isLeaving: true };
}

/** An unread count: lands when it appears, bumps when it grows, shrinks away at zero. */
export function CountBadge({
  count,
  max,
  label,
  className,
}: {
  count: number;
  /** Above this it shows "max+". */
  max?: number;
  /** Read in place of the number. */
  label?: string;
  className: string;
}) {
  const { shown, isLeaving } = usePresence(count > 0 ? count : null);
  const ref = useRef<HTMLSpanElement>(null);
  const previous = useRef(count);
  useEffect(() => {
    const hasGrown = previous.current > 0 && count > previous.current;
    previous.current = count;
    if (!hasGrown || isMotionReduced()) return;
    ref.current?.animate([{}, { transform: "scale(1.2)", offset: 0.35 }, {}], {
      duration: BUMP_MS,
      easing: "ease-out",
    });
  }, [count]);
  if (shown === null) return null;
  return (
    <span ref={ref} className={cx(className, isLeaving ? "land-out" : "land-in")}>
      {label && !isLeaving && <span className="sr-only">{label}</span>}
      <span aria-hidden={isLeaving || label !== undefined}>
        {max !== undefined && shown > max ? `${max}+` : shown}
      </span>
    </span>
  );
}
