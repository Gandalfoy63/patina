import { X } from "lucide-react";
import { type ReactNode, useEffect, useRef } from "react";
import { cx } from "../cx";
import { IconButton } from "./Button";

type DialogProps = {
  isOpen: boolean;
  title: string;
  closeLabel: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
  /** `lg` for dialogs that show lists or plans; `side` for a full-height panel on the right, like Steam's quick settings. */
  size?: "md" | "lg" | "side";
};

/** Mark the element to focus on open with `data-autofocus`; else, or while it is disabled, the first field. */
const FIRST_FIELD = "input:not([disabled]), select:not([disabled]), textarea:not([disabled])";

const SIZE_CLASSES = {
  md: "m-auto max-w-lg rounded-lg border",
  lg: "m-auto max-w-3xl rounded-lg border",
  side: "panel-in my-0 mr-0 ml-auto h-full max-h-none max-w-md border-l",
} as const;

/**
 * A modal dialog on the native <dialog> element: Escape closes it, focus is
 * trapped inside, and the page behind is inert. Put `data-autofocus` on the
 * element that should take focus when it opens; inputs get it by default.
 */
export function Dialog({
  isOpen,
  title,
  closeLabel,
  onClose,
  children,
  footer,
  size = "md",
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
    if (!isOpen && dialog.open) {
      dialog.close();
      // WebKitGTK does not return focus to the opener, which strands keyboard
      // and controller users on the page body.
      if (openerRef.current?.isConnected) openerRef.current.focus();
      openerRef.current = null;
    }
  }, [isOpen]);

  // Callers often unmount an open dialog instead of closing it; give focus back then too.
  useEffect(
    () => () => {
      if (openerRef.current?.isConnected) openerRef.current.focus();
    },
    [],
  );

  return (
    <dialog
      ref={dialogRef}
      onClose={onClose}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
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
            <IconButton icon={X} label={closeLabel} size="sm" onClick={onClose} />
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
  );
}
