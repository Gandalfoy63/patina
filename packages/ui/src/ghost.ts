import { LEAVE_MS } from "./motion";

/** Puts a picture over the page for `ms`. On a timer, so it goes even if its animation never ends. */
export function showGhost(ghost: HTMLElement, ms: number): void {
  ghost.inert = true;
  ghost.setAttribute("aria-hidden", "true");
  document.body.append(ghost);
  // Older WebKit has no popovers: the z-index in motion.css does then.
  if (ghost.hasAttribute("popover") && "showPopover" in ghost) ghost.showPopover();
  window.setTimeout(() => ghost.remove(), ms);
}

/**
 * Fades out `picture`, an item no longer in `list`, where it last was. It lies
 * over the page and out of React's reach. `picture` must not be in the document.
 */
export function fadeOutItem(
  picture: HTMLElement,
  list: HTMLElement,
  place: { left: number; top: number; width: number; height: number },
): void {
  // An open dialog inside would show again, as a plain box on the page.
  for (const dialog of picture.querySelectorAll("dialog")) dialog.remove();
  // A radio button would join the real group again and uncheck it.
  for (const input of picture.querySelectorAll("input")) input.removeAttribute("name");
  Object.assign(picture.style, {
    position: "absolute",
    left: `${place.left}px`,
    top: `${place.top}px`,
    width: `${place.width}px`,
    height: `${place.height}px`,
    margin: "0",
    listStyle: "none",
  });
  const ghost = document.createElement("div");
  ghost.className = "motion-ghost";
  // An open dialog is in the top layer, above everything on the page. Only for
  // a list inside it: an item leaving the page behind must stay behind.
  if (list.closest("dialog[open]")) ghost.setAttribute("popover", "manual");
  ghost.append(picture);
  showGhost(ghost, LEAVE_MS);
  picture.animate([{}, { opacity: 0, transform: "scale(0.98)" }], {
    duration: LEAVE_MS,
    easing: "ease-out",
    fill: "forwards",
  });
}
