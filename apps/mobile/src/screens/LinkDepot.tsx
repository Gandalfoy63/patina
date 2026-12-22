import { Button, Field, Logo, Textarea, useT } from "@patina/ui";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Format, scan } from "@tauri-apps/plugin-barcode-scanner";
import { Link2, QrCode } from "lucide-react";
import { useState } from "react";
import { describeError } from "../ErrorMessage";
import { api, keys } from "../lib/ipc";

/** Links the phone with a key of its own, shown by the Depot admin page as a QR code. */
export function LinkDepot({ onLinked }: { onLinked: (depotName: string) => void }) {
  const t = useT();
  const client = useQueryClient();
  const [link, setLink] = useState("");
  const [scanError, setScanError] = useState(false);
  const linkDepot = useMutation({
    mutationFn: (text: string) => api.linkDepot(text.trim()),
    onSuccess: (status) => {
      onLinked(status.depot_name ?? "");
      client.setQueryData(keys.status, status);
    },
  });
  const scanCode = async () => {
    setScanError(false);
    try {
      const scanned = await scan({ formats: [Format.QRCode] });
      setLink(scanned.content);
      linkDepot.mutate(scanned.content);
    } catch {
      // No camera, no permission, or the person closed the scanner.
      setScanError(true);
    }
  };
  return (
    <div className="list-in mx-auto flex max-w-md flex-col gap-6 p-6">
      <header className="flex flex-col items-center gap-3 text-center">
        <Logo size={64} />
        <h1 className="font-semibold text-fg text-xl">{t("link-title")}</h1>
        <p className="text-fg-muted">{t("link-hint")}</p>
      </header>
      <Button icon={QrCode} onClick={() => void scanCode()} isLoading={linkDepot.isPending}>
        {t("link-scan")}
      </Button>
      {scanError && <p className="reveal-in text-fg-muted text-sm">{t("link-scan-failed")}</p>}
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          if (link.trim()) linkDepot.mutate(link);
        }}
      >
        <Field label={t("link-paste")}>
          {(id) => (
            <Textarea
              id={id}
              rows={3}
              value={link}
              autoComplete="off"
              spellCheck={false}
              placeholder="patina://depot/link?..."
              onChange={(event) => setLink(event.target.value)}
            />
          )}
        </Field>
        <Button
          type="submit"
          variant="secondary"
          icon={Link2}
          disabled={!link.trim() || linkDepot.isPending}
        >
          {t("link-action")}
        </Button>
      </form>
      {linkDepot.isError && (
        <p role="alert" className="reveal-in text-danger">
          {describeError(t, linkDepot.error)}
        </p>
      )}
    </div>
  );
}
