import { X } from "lucide-react";
import {
  Component,
  type ReactNode,
  type RefObject,
  useEffect,
  useLayoutEffect,
  useRef,
} from "react";
import { cx } from "../cx";
import { showGhost } from "../ghost";
import { isMotionReduced } from "../motion";
import { IconButton } from "./Button";

type DialogProps = {
  isOpen: boolean;
  title: string;
  closeLabel: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
  /** Buttons at the top, before the close button. */
  actions?: ReactNode;
  /** `lg` for dialogs that show lists or plans; `side` for a full-height panel on the right, like Steam's quick settings. */
  size?: "md" | "lg" | "side";
  /** While something runs that closing would not stop: no close button, and Escape does nothing. */
  isLocked?: boolean;
};

/** Mark the element to focus on open with `data-autofocus`; else, or while it is disabled, the first field. */
const FIRST_FIELD = "input:not([disabled]), select:not([disabled]), textarea:not([disabled])";

const SIZE_CLASSES = {
  md: "m-auto max-w-lg rounded-lg border",
  lg: "m-auto max-w-3xl rounded-lg border",
  side: "panel-in my-0 mr-0 ml-auto h-full max-h-none max-w-md border-l",
} as const;

/** Just past the exit animations in motion.css, which end by 150 ms. */
const GHOST_MS = 160;
/** What the dialog inherits from its place in the page, which its copy on <body> would lose. */
const INHERITED = [
  "--color-accent",
  "--color-focus",
  "font-size",
  "line-height",
  "text-align",
  "white-space",
];

/**
 * Copies an open dialog as it looks now and returns what shows the copy
 * fading out. The dialog itself closes at once: focus, the page behind and a
 * reopening never wait for the exit, and there is no closing state to get
 * stuck in. The copy is a picture: inert, hidden from screen readers, and
 * removed on a timer.
 */
function copyForExit(dialog: HTMLDialogElement | null): (() => void) | null {
  if (!dialog?.open || isMotionReduced()) return null;
  const rect = dialog.getBoundingClientRect();
  const style = getComputedStyle(dialog);
  const copy = dialog.cloneNode(true) as HTMLDialogElement;

  // Cloning leaves out scroll positions and what canvases show.
  const originals = dialog.querySelectorAll<HTMLElement>("*");
  const copies = copy.querySelectorAll<HTMLElement>("*");
  const scrolled: { element: HTMLElement; top: number; left: number }[] = [];
  originals.forEach((original, index) => {
    const element = copies[index];
    if (!element) return;
    if (original.scrollTop || original.scrollLeft) {
      scrolled.push({ element, top: original.scrollTop, left: original.scrollLeft });
    }
    if (original instanceof HTMLCanvasElement && original.width > 0 && original.height > 0) {
      (element as HTMLCanvasElement).getContext("2d")?.drawImage(original, 0, 0);
    }
  });
  // Nothing in the copy may load, play or answer for the real thing.
  for (const element of copy.querySelectorAll("dialog, iframe, video, audio")) element.remove();
  // A copied radio button would join the real group and uncheck it.
  for (const input of copy.querySelectorAll("input")) input.removeAttribute("name");

  // A div, not a <dialog>: controller and arrow navigation look for `dialog[open]`.
  const panel = document.createElement("div");
  panel.className = `${dialog.className} dialog-ghost-panel`;
  panel.append(...copy.childNodes);
  // Closed while still opening: leave from where the entrance had got to.
  panel.style.opacity = style.opacity;
  panel.style.left = `${rect.left}px`;
  panel.style.top = `${rect.top}px`;
  panel.style.width = `${rect.width}px`;
  panel.style.height = `${rect.height}px`;
  scrolled.push({ element: panel, top: dialog.scrollTop, left: dialog.scrollLeft });

  const scrim = document.createElement("div");
  scrim.className = "dialog-ghost-scrim";
  scrim.style.opacity = getComputedStyle(dialog, "::backdrop").opacity || "1";

  const ghost = document.createElement("div");
  ghost.className = "dialog-ghost";
  // In the top layer, so it also shows over a dialog that stays open under it.
  ghost.setAttribute("popover", "manual");
  for (const name of INHERITED) ghost.style.setProperty(name, style.getPropertyValue(name));
  ghost.append(scrim, panel);

  return () => {
    showGhost(ghost, GHOST_MS);
    for (const { element, top, left } of scrolled) {
      element.scrollTop = top;
      element.scrollLeft = left;
    }
  };
}

type ExitProps = {
  isOpen: boolean;
  dialogRef: RefObject<HTMLDialogElement | null>;
  children: ReactNode;
};

/**
 * Plays the exit whether the caller closes the dialog or unmounts it. A class,
 * because only `getSnapshotBeforeUpdate` sees the last content: by the time
 * any hook runs, React has already removed or changed it.
 */
class DialogExit extends Component<ExitProps> {
  override getSnapshotBeforeUpdate(previous: ExitProps): (() => void) | null {
    const isClosing = previous.isOpen && !this.props.isOpen;
    return isClosing ? copyForExit(this.props.dialogRef.current) : null;
  }

  override componentDidUpdate(_props: ExitProps, _state: unknown, showExit: (() => void) | null) {
    showExit?.();
  }

  override componentWillUnmount() {
    const dialog = this.props.dialogRef.current;
    const showExit = copyForExit(dialog);
    // Strict mode only pretends to unmount: the dialog is then still in the page.
    if (showExit) queueMicrotask(() => !dialog?.isConnected && showExit());
  }

  override render() {
    return this.props.children;
  }
}

/**
 * A modal dialog on the native <dialog> element: Escape closes it, focus is
 * trapped inside, and the page behind is inert. Put `data-autofocus` on the
 * element that should take focus when it opens; inputs get it by default.
 */
export function Dialog({
  isOpen,
  title,
  closeLabel,
  actions,
  onClose,
  children,
  footer,
  size = "md",
  isLocked = false,
}: DialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const openerRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (isOpen && !dialog.open) {
      openerRef.current =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      dialog.showModal();
      // React's autoFocus runs before showModal, which then moves focus to the
      // first button (the close button). Focus the intended field instead.
      const target =
        dialog.querySelector<HTMLElement>("[data-autofocus]:not([disabled])") ??
        dialog.querySelector<HTMLElement>(FIRST_FIELD);
      target?.focus();
    }
  }, [isOpen]);

  // Before the next paint: the content is already gone, and an empty box would flash.
  useLayoutEffect(() => {
    const dialog = dialogRef.current;
    if (isOpen || !dialog?.open) return;
    dialog.close();
    // WebKitGTK does not return focus to the opener, which strands keyboard
    // and controller users on the page body.
    if (openerRef.current?.isConnected) openerRef.current.focus();
    openerRef.current = null;
  }, [isOpen]);

  // Callers often unmount an open dialog instead of closing it; give focus back then too.
  useEffect(
    () => () => {
      if (openerRef.current?.isConnected) openerRef.current.focus();
    },
    [],
  );

  return (
    <DialogExit isOpen={isOpen} dialogRef={dialogRef}>
      <dialog
        ref={dialogRef}
        onClose={onClose}
        onCancel={(event) => {
          event.preventDefault();
          if (!isLocked) onClose();
        }}
        onKeyDown={(event) => {
          // Chromium closes a dialog on the second Escape without asking.
          if (isLocked && event.key === "Escape") event.preventDefault();
        }}
        className={cx(
          "w-full border-border bg-surface-raised p-0 text-fg shadow-overlay backdrop:bg-scrim",
          SIZE_CLASSES[size],
        )}
      >
        {isOpen && (
          <div className={cx("flex flex-col", size === "side" && "h-full")}>
            <header className="flex items-center justify-between gap-4 border-b border-border px-6 py-4">
              <h2 className="text-lg font-semibold">{title}</h2>
              <div className="flex shrink-0 items-center gap-1">
                {actions}
                {!isLocked && (
                  <IconButton icon={X} label={closeLabel} size="sm" onClick={onClose} />
                )}
              </div>
            </header>
            <div className={cx("px-6 py-4", size === "side" && "min-h-0 flex-1 overflow-y-auto")}>
              {children}
            </div>
            {footer && (
              <footer className="flex justify-end gap-3 border-t border-border px-6 py-4">
                {footer}
              </footer>
            )}
          </div>
        )}
      </dialog>
    </DialogExit>
  );
}
