import { Button, ErrorState, type Translate, useT } from "@patina/ui";
import { RotateCw } from "lucide-react";
import { CompanionError } from "./lib/ipc";

export function describeError(t: Translate, error: unknown): string {
  if (error instanceof CompanionError) return t(`error-${error.code}`);
  return t("error-internal");
}

export function QueryError({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const t = useT();
  return (
    <ErrorState
      title={t("error-title")}
      message={describeError(t, error)}
      action={
        <Button variant="secondary" icon={RotateCw} onClick={onRetry}>
          {t("action-retry")}
        </Button>
      }
    />
  );
}
