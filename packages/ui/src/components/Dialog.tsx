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
  className?: string;
};

/**
 * A modal dialog on the native <dialog> element: Escape closes it, focus is
 * trapped inside, and the page behind is inert.
 */
export function Dialog({
  isOpen,
  title,
  closeLabel,
  onClose,
  children,
  footer,
  className,
}: DialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (isOpen && !dialog.open) dialog.showModal();
    if (!isOpen && dialog.open) dialog.close();
  }, [isOpen]);

  return (
    <dialog
      ref={dialogRef}
      onClose={onClose}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      className={cx(
        "m-auto w-full max-w-lg rounded-lg border border-border bg-surface-raised p-0 text-fg shadow-overlay backdrop:bg-scrim",
        className,
      )}
    >
      {isOpen && (
        <div className="flex flex-col">
          <header className="flex items-center justify-between gap-4 border-b border-border px-6 py-4">
            <h2 className="text-lg font-semibold">{title}</h2>
            <IconButton icon={X} label={closeLabel} size="sm" onClick={onClose} />
          </header>
          <div className="px-6 py-4">{children}</div>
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
