import { Button, Dialog, Skeleton, useT } from "@patina/ui";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Unlink } from "lucide-react";
import { useState } from "react";
import { describeError, QueryError } from "../ErrorMessage";
import { api, keys } from "../lib/ipc";

export function Settings() {
  const t = useT();
  const client = useQueryClient();
  const [isConfirming, setIsConfirming] = useState(false);
  const status = useQuery({ queryKey: keys.status, queryFn: api.getStatus });
  const unlink = useMutation({
    mutationFn: api.unlinkDepot,
    onSuccess: () => client.resetQueries(),
  });
  return (
    <section aria-labelledby="settings-heading" className="flex flex-col gap-4">
      <h1 id="settings-heading" className="font-semibold text-fg text-xl">
        {t("settings-title")}
      </h1>
      {status.isPending && <Skeleton className="h-20" />}
      {status.isError && <QueryError error={status.error} onRetry={() => void status.refetch()} />}
      {status.data && (
        <div className="flex flex-col gap-1 rounded-md border border-border bg-surface p-4">
          <p className="font-semibold text-fg">{status.data.depot_name}</p>
          <p className="text-fg-muted">
            {t("settings-signed-in-as", { name: status.data.display_name ?? "" })}
          </p>
        </div>
      )}
      <div>
        <Button variant="danger" icon={Unlink} onClick={() => setIsConfirming(true)}>
          {t("settings-unlink")}
        </Button>
      </div>
      <Dialog
        isOpen={isConfirming}
        title={t("settings-unlink-title")}
        closeLabel={t("action-close")}
        onClose={() => setIsConfirming(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setIsConfirming(false)}>
              {t("action-cancel")}
            </Button>
            <Button
              variant="danger"
              icon={Unlink}
              isLoading={unlink.isPending}
              onClick={() => unlink.mutate()}
            >
              {t("settings-unlink")}
            </Button>
          </>
        }
      >
        <p className="text-fg-muted">{t("settings-unlink-hint")}</p>
        {unlink.isError && (
          <p role="alert" className="reveal-in mt-3 text-danger">
            {describeError(t, unlink.error)}
          </p>
        )}
      </Dialog>
    </section>
  );
}
