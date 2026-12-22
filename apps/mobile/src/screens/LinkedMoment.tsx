import { type CartridgeForm, CartridgeMark } from "@patina/ui";
import { useEffect, useState } from "react";

const MARK_SIZE_PX = 128;
/** Long enough to see one cartridge before the stack opens. */
const JOIN_AT_MS = 260;
const LEAVE_AT_MS = 1_400;
/** Matches `--duration-slow`, which the fade uses. */
const FADE_MS = 250;

/**
 * The phone just joined a Depot: Patina's cartridge opens into the Depot's
 * stack, over the library that is already loading behind. A touch skips it.
 */
export function LinkedMoment({ depotName, onDone }: { depotName: string; onDone: () => void }) {
  const [form, setForm] = useState<CartridgeForm>("patina");
  const [isLeaving, setIsLeaving] = useState(false);

  useEffect(() => {
    const join = window.setTimeout(() => setForm("depot"), JOIN_AT_MS);
    const leave = window.setTimeout(() => setIsLeaving(true), LEAVE_AT_MS);
    return () => {
      window.clearTimeout(join);
      window.clearTimeout(leave);
    };
  }, []);

  useEffect(() => {
    if (!isLeaving) return;
    const done = window.setTimeout(onDone, FADE_MS);
    return () => window.clearTimeout(done);
  }, [isLeaving, onDone]);

  return (
    <div
      aria-hidden
      onPointerDown={() => setIsLeaving(true)}
      className={`fixed inset-0 z-50 flex flex-col items-center justify-center gap-6 bg-canvas p-6 transition-opacity duration-(--duration-slow) ease-standard ${
        isLeaving ? "pointer-events-none opacity-0" : ""
      }`}
    >
      <CartridgeMark size={MARK_SIZE_PX} form={form} className="fade-in" />
      <p
        className={`max-w-full truncate font-semibold text-fg text-xl transition-[opacity,translate] duration-(--duration-slow) ease-standard ${
          form === "depot" ? "" : "translate-y-3 opacity-0"
        }`}
      >
        {depotName}
      </p>
    </div>
  );
}
