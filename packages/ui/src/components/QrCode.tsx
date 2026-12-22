import { useMemo } from "react";
import { encode } from "uqr";
import { cx } from "../cx";

/** Scanners need four light modules around the code. */
const QUIET_ZONE = 4;

type QrCodeProps = {
  /** What the code holds. It is drawn, never sent anywhere. */
  value: string;
  /** Read by screen readers instead of the code. */
  label: string;
  size?: number;
  className?: string;
};

/** A QR code drawn as one SVG path, medium error correction. */
export function QrCode({ value, label, size = 224, className }: QrCodeProps) {
  const { path, extent } = useMemo(() => {
    const code = encode(value, { ecc: "M", border: 0 });
    const commands: string[] = [];
    code.data.forEach((row, y) => {
      row.forEach((isDark, x) => {
        if (isDark) commands.push(`M${x + QUIET_ZONE} ${y + QUIET_ZONE}h1v1h-1z`);
      });
    });
    return { path: commands.join(""), extent: code.size + QUIET_ZONE * 2 };
  }, [value]);
  return (
    <svg
      role="img"
      aria-label={label}
      width={size}
      height={size}
      viewBox={`0 0 ${extent} ${extent}`}
      shapeRendering="crispEdges"
      className={cx("rounded-sm bg-code-light", className)}
    >
      {/* Keyed, so a renewed code fades in instead of swapping under the eye. */}
      <path key={path} d={path} className="fade-in fill-code-dark" />
    </svg>
  );
}
