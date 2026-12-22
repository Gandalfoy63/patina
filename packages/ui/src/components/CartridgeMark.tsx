import { type ReactNode, useEffect, useId, useRef, useState } from "react";
import { CARTRIDGE, MARK_VIEWBOX } from "../brand/geometry";
import { cx } from "../cx";
import { isMotionReduced } from "../motion";
import { AnimatedMark, StillMark } from "./Logo";
import "../brand/logo.css";
import "../brand/mark.css";

/** `patina` is the cartridge P; `depot` is the Depot's stack of cartridges. */
export type CartridgeForm = "patina" | "depot";
/** `intro` plays the logo's intro, `spin` turns like a coin until it changes, `still` rests. */
export type CartridgeMotion = "intro" | "spin" | "still";

const LABELS: Record<CartridgeForm, string> = { patina: "Patina", depot: "Patina Depot" };

/**
 * The cartridges behind, without their connectors: those never show, and
 * leaving them in lets slivers through while the stack moves.
 */
const BODY_BEHIND = "M56 24 H168 L200 56 V200 H56 Z";
/** Clear space around each cartridge of the stack, in grid units. */
const STACK_GAP = 9;
/** Room for the stack while it overshoots. */
const STACK_BOUNDS = { x: -128, y: -128, width: 512, height: 512 };

const TURN_MS = 1100;
const KNOCK_MS = 560;
/** The logo's knock (patina-logo-knock in logo.css) as shares of its full strength. */
const KNOCK_SHIFT = 18;
const KNOCK_TILT = 5;
const KNOCK_SWINGS = [
  { offset: 0, share: 0 },
  { offset: 0.16, share: 1 },
  { offset: 0.44, share: -0.3 },
  { offset: 0.7, share: 0.1 },
  { offset: 1, share: 0 },
];
/** Opening the stack kicks the front cartridge back; closing lands on it. */
const OPEN_KNOCK = -0.4;
const CLOSE_KNOCK = 0.4;
const CLOSE_KNOCK_DELAY_MS = 380;

type CartridgeMarkProps = {
  /** Side of the square drawing in pixels. The cartridge is 208/256 of it tall, in both forms. */
  size: number;
  form?: CartridgeForm;
  motion?: CartridgeMotion;
  className?: string;
  /** After `motion` leaves `spin`: the turn is finished and the knock starts. */
  onSpinEnd?: () => void;
  /** Later than `onSpinEnd`: the knock has played too. */
  onSpinSettled?: () => void;
};

/** The cartridge P alone, as an actor: it can enter, spin, and turn into the Depot's stack. */
export function CartridgeMark({
  size,
  form = "patina",
  motion = "still",
  className,
  onSpinEnd,
  onSpinSettled,
}: CartridgeMarkProps) {
  const id = `patina-mark-${useId().replace(/[^\w-]/g, "")}`;
  const svgRef = useRef<SVGSVGElement>(null);
  const intro = useIntro(motion);
  useSpin(svgRef, motion, onSpinEnd, onSpinSettled);
  useMorphKnock(svgRef, form);
  return (
    <span
      className={cx("inline-block shrink-0", className)}
      style={{ width: size, height: size, perspective: size * 4 }}
    >
      <svg
        ref={svgRef}
        role="img"
        aria-label={LABELS[form]}
        viewBox={MARK_VIEWBOX}
        width={size}
        height={size}
        overflow="visible"
        className={cx("block", intro.isShown && "patina-logo-intro")}
      >
        <MarkLayers id={id} form={form}>
          {intro.isShown ? <AnimatedMark key={intro.playCount} id={id} /> : <StillMark />}
        </MarkLayers>
      </svg>
    </span>
  );
}

type MarkLayersProps = {
  id: string;
  form: CartridgeForm;
  /** The front cartridge, with its P. */
  children: ReactNode;
};

/**
 * Three cartridges on one 256 grid, the same centre in both forms. The two
 * behind are cut by masks instead of outlined in the background's colour, so
 * the gaps and the P stay clear on any surface.
 */
export function MarkLayers({ id, form, children }: MarkLayersProps) {
  const middleMask = `${id}-middle`;
  const backMask = `${id}-back`;
  const cutout = {
    d: CARTRIDGE,
    fill: "black",
    stroke: "black",
    strokeWidth: STACK_GAP * 2,
  };
  const frontCutout = (
    <g className="patina-mark-front">
      <path className="patina-mark-knock" {...cutout} />
    </g>
  );
  return (
    <g className="patina-mark" data-form={form}>
      <defs>
        <mask id={middleMask} maskUnits="userSpaceOnUse" {...STACK_BOUNDS}>
          <rect {...STACK_BOUNDS} fill="white" />
          {frontCutout}
        </mask>
        <mask id={backMask} maskUnits="userSpaceOnUse" {...STACK_BOUNDS}>
          <rect {...STACK_BOUNDS} fill="white" />
          <path {...cutout} />
          {frontCutout}
        </mask>
      </defs>
      <g className="patina-mark-behind">
        <g mask={`url(#${backMask})`}>
          <path className="patina-mark-back fill-brand" d={BODY_BEHIND} />
        </g>
        <path className="fill-brand" d={BODY_BEHIND} mask={`url(#${middleMask})`} />
      </g>
      <g className="patina-mark-front">
        <g className="patina-mark-knock" data-solid>
          {children}
        </g>
      </g>
    </g>
  );
}

/**
 * Keeps the intro's drawing after `motion` moves on to `still`, so an intro
 * that is still playing is not cut short. Spinning drops it.
 */
function useIntro(motion: CartridgeMotion): { isShown: boolean; playCount: number } {
  const [intro, setIntro] = useState({
    motion,
    isShown: motion === "intro",
    playCount: 0,
  });
  if (intro.motion === motion) return intro;
  const next = {
    motion,
    isShown: motion === "intro" || (motion === "still" && intro.isShown),
    playCount: motion === "intro" ? intro.playCount + 1 : intro.playCount,
  };
  setIntro(next);
  return next;
}

/** Turns the mark while `motion` is `spin`, then lets the turn end, knocks, and reports. */
function useSpin(
  svgRef: React.RefObject<SVGSVGElement | null>,
  motion: CartridgeMotion,
  onEnd: (() => void) | undefined,
  onSettled: (() => void) | undefined,
) {
  const onEndRef = useRef(onEnd);
  const onSettledRef = useRef(onSettled);
  const isSpinning = useRef(false);
  const turn = useRef<Animation | null>(null);
  const knocks = useRef<Animation[]>([]);

  useEffect(() => {
    onEndRef.current = onEnd;
    onSettledRef.current = onSettled;
  }, [onEnd, onSettled]);

  useEffect(() => {
    const svg = svgRef.current;
    if (!svg) return;
    if (motion === "spin") {
      isSpinning.current = true;
      for (const knock of knocks.current) knock.cancel();
      if (isMotionReduced()) return;
      if (turn.current) {
        // Asked to spin again before the last turn ended: keep turning.
        turn.current.onfinish = null;
        turn.current.effect?.updateTiming({ iterations: Number.POSITIVE_INFINITY });
        return;
      }
      svg.style.willChange = "transform";
      turn.current = svg.animate(
        [{ transform: "rotateY(0deg)" }, { transform: "rotateY(360deg)" }],
        {
          duration: TURN_MS,
          easing: "cubic-bezier(0.45, 0, 0.55, 1)",
          iterations: Number.POSITIVE_INFINITY,
        },
      );
      return;
    }
    if (!isSpinning.current) return;
    isSpinning.current = false;
    const current = turn.current;
    const endTurn = () => {
      turn.current = null;
      svg.style.willChange = "";
    };
    if (!current || isMotionReduced()) {
      current?.cancel();
      endTurn();
      onEndRef.current?.();
      onSettledRef.current?.();
      return;
    }
    current.onfinish = () => {
      endTurn();
      knocks.current = playKnock(svg, 1);
      onEndRef.current?.();
      const [first] = knocks.current;
      if (first) first.onfinish = () => onSettledRef.current?.();
    };
    // Each turn starts and ends at rest, so stopping after this one is smooth.
    const turnsDone = current.effect?.getComputedTiming().currentIteration ?? 0;
    current.effect?.updateTiming({ iterations: turnsDone + 1 });
  }, [svgRef, motion]);

  useEffect(
    () => () => {
      turn.current?.cancel();
      turn.current = null;
      for (const knock of knocks.current) knock.cancel();
    },
    [],
  );
}

/** The front cartridge feels the others leave and come back. */
function useMorphKnock(svgRef: React.RefObject<SVGSVGElement | null>, form: CartridgeForm) {
  const shownForm = useRef(form);
  useEffect(() => {
    if (shownForm.current === form) return;
    shownForm.current = form;
    const svg = svgRef.current;
    if (!svg || isMotionReduced()) return;
    if (form === "depot") playKnock(svg, OPEN_KNOCK);
    else playKnock(svg, CLOSE_KNOCK, CLOSE_KNOCK_DELAY_MS);
  }, [svgRef, form]);
}

/** Knocks the front cartridge, at a share of the logo's own knock. */
function playKnock(svg: SVGSVGElement, strength: number, delay = 0): Animation[] {
  const isStack = svg.querySelector(".patina-mark")?.getAttribute("data-form") === "depot";
  // In the stack the gap follows the front cartridge. Alone, it must stay put,
  // or the cartridges hidden behind would show at the edge.
  const targets = svg.querySelectorAll(
    isStack ? ".patina-mark-knock" : ".patina-mark-knock[data-solid]",
  );
  const frames = KNOCK_SWINGS.map(({ offset, share }) => ({
    offset,
    easing: "cubic-bezier(0.2, 0, 0, 1)",
    transform: `translateX(${KNOCK_SHIFT * share * strength}px) rotate(${KNOCK_TILT * share * strength}deg)`,
  }));
  return Array.from(targets, (target) => target.animate(frames, { duration: KNOCK_MS, delay }));
}
