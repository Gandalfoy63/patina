import { Component, createRef, Fragment, type ReactNode } from "react";
import { cx } from "../cx";
import { fadeOutItem } from "../ghost";
import { ARRIVE_MS, EASE_OUT_SOFT, GLIDE_MS, isMotionReduced } from "../motion";

/** More than this at once is a new list, not items coming and going. */
const MAX_CHANGES = 8;
const MIN_MOVE_PX = 1;

type MotionListProps<T> = {
  items: readonly T[];
  itemKey: (item: T) => string | number;
  /** Must render exactly one element. */
  children: (item: T) => ReactNode;
  as?: "div" | "ul";
  className?: string;
  /** Shown in place of the list when there are no items. */
  empty?: ReactNode;
  /** The items rise in one by one on arrival, in place of the list as a whole. */
  isStaggered?: boolean;
  /** Such as the search text: when it changes with the items, nothing moves. */
  scope?: string;
};

type Leaving = { node: HTMLElement; rect: DOMRect };
type Snapshot = { tops: Map<Element, number>; leaving: Leaving[] };

/** The layout position of `node` from the top of `origin`, whatever is moving. */
function topFrom(origin: HTMLElement, node: HTMLElement): number {
  return node.offsetParent === origin ? node.offsetTop : node.offsetTop - origin.offsetTop;
}

/** The items of the list, then what follows it on the page, with their positions. */
function measure(list: HTMLElement): Map<HTMLElement, number> {
  const tops = new Map<HTMLElement, number>();
  for (const node of list.children) {
    if (node instanceof HTMLElement) tops.set(node, topFrom(list, node));
  }
  const parent = list.parentElement;
  for (let node = list.nextElementSibling; parent && node; node = node.nextElementSibling) {
    if (node instanceof HTMLElement) tops.set(node, topFrom(parent, node));
  }
  return tops;
}

function isOnScreen(rect: DOMRect): boolean {
  return rect.bottom > 0 && rect.top < window.innerHeight;
}

/**
 * A short list whose items leave, arrive and close ranks smoothly. The data
 * and the layout change at once; only the drawing catches up, so nothing
 * waits for an animation. Not for virtualized lists.
 *
 * A class because only getSnapshotBeforeUpdate sees the page right before
 * React changes it.
 */
export class MotionList<T> extends Component<MotionListProps<T>> {
  private readonly listRef = createRef<HTMLDivElement & HTMLUListElement>();

  override getSnapshotBeforeUpdate(previous: MotionListProps<T>): Snapshot | null {
    const list = this.listRef.current;
    if (!list || previous.scope !== this.props.scope || isMotionReduced()) return null;
    const kept = new Set(this.props.items.map(this.props.itemKey));
    const leaving: Leaving[] = [];
    previous.items.forEach((item, index) => {
      const node = list.children[index];
      if (kept.has(previous.itemKey(item)) || !(node instanceof HTMLElement)) return;
      leaving.push({ node, rect: node.getBoundingClientRect() });
    });
    return { tops: measure(list), leaving };
  }

  override componentDidUpdate(
    _props: MotionListProps<T>,
    _state: unknown,
    snapshot: Snapshot | null,
  ) {
    const list = this.listRef.current;
    if (!list || !snapshot) return;
    const { tops, leaving } = snapshot;
    // Measured before the leaving items go back on the page.
    const now = measure(list);
    const arrived: HTMLElement[] = [];
    const moved: { node: HTMLElement; distance: number }[] = [];
    for (const [node, top] of now) {
      const before = tops.get(node);
      if (before === undefined) {
        if (node.parentElement === list) arrived.push(node);
      } else if (
        Math.abs(before - top) >= MIN_MOVE_PX &&
        isOnScreen(node.getBoundingClientRect())
      ) {
        moved.push({ node, distance: before - top });
      }
    }
    if (leaving.length > MAX_CHANGES || arrived.length > MAX_CHANGES) return;
    for (const { node, distance } of moved) {
      // Added to a move still running, so an interrupted one does not jump.
      node.animate([{ transform: `translateY(${distance}px)` }, { transform: "none" }], {
        duration: GLIDE_MS,
        easing: EASE_OUT_SOFT,
        composite: "add",
      });
    }
    for (const node of arrived) {
      // Instead of the shared entrance, whose delay grows with the position.
      node.style.animation = "none";
      node.animate([{ opacity: 0, transform: "translateY(12px)" }, {}], {
        duration: ARRIVE_MS,
        easing: EASE_OUT_SOFT,
        fill: "backwards",
      });
    }
    for (const { node, rect } of leaving) {
      if (isOnScreen(rect)) fadeOutItem(node, list, rect);
    }
  }

  override render() {
    const { items, itemKey, children, as: Tag = "div", className, empty, isStaggered } = this.props;
    return (
      <>
        {items.length === 0 && empty}
        <Tag
          ref={this.listRef}
          hidden={items.length === 0}
          className={cx(className, isStaggered && "list-in animate-none")}
        >
          {items.map((item) => (
            <Fragment key={itemKey(item)}>{children(item)}</Fragment>
          ))}
        </Tag>
      </>
    );
  }
}
