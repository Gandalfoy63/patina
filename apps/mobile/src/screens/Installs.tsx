import type { RemoteInstall } from "@patina/bindings/RemoteInstall";
import type { RemoteInstallState } from "@patina/bindings/RemoteInstallState";
import {
  Badge,
  type BadgeTone,
  EmptyState,
  formatBytes,
  formatRelativeTime,
  IconButton,
  MotionList,
  Progress,
  Skeleton,
  useI18n,
} from "@patina/ui";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Ban,
  CircleAlert,
  CircleCheck,
  Clock,
  Download,
  type LucideIcon,
  Trash2,
  X,
} from "lucide-react";
import { describeError, QueryError } from "../ErrorMessage";
import { api, keys } from "../lib/ipc";

/** Each PC reports progress about every 10 seconds; checking twice as often is enough. */
const ACTIVE_REFRESH_MS = 5_000;
const SKELETON_ROWS = 3;

const STATES: Record<RemoteInstallState, { tone: BadgeTone; icon: LucideIcon }> = {
  queued: { tone: "neutral", icon: Clock },
  downloading: { tone: "info", icon: Download },
  installed: { tone: "success", icon: CircleCheck },
  failed: { tone: "danger", icon: CircleAlert },
  cancelled: { tone: "neutral", icon: Ban },
};

const isActive = (install: RemoteInstall) =>
  install.state === "queued" || install.state === "downloading";

/** Installs asked for from this phone and the person's other devices, per PC. */
export function Installs() {
  const { t } = useI18n();
  const installs = useQuery({
    queryKey: keys.installs,
    queryFn: api.listRemoteInstalls,
    refetchInterval: (query) => (query.state.data?.some(isActive) ? ACTIVE_REFRESH_MS : false),
  });
  const byDevice = new Map<string, RemoteInstall[]>();
  for (const install of installs.data ?? []) {
    const name = install.device_name || t("installs-unknown-pc");
    byDevice.set(name, [...(byDevice.get(name) ?? []), install]);
  }
  return (
    <section aria-labelledby="installs-heading" className="flex flex-col gap-4">
      <h1 id="installs-heading" className="font-semibold text-fg text-xl">
        {t("installs-title")}
      </h1>
      {installs.isPending && (
        <div className="flex flex-col gap-2">
          {Array.from({ length: SKELETON_ROWS }, (_, index) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: fixed placeholders
            <Skeleton key={index} className="h-20" />
          ))}
        </div>
      )}
      {installs.isError && (
        <QueryError error={installs.error} onRetry={() => void installs.refetch()} />
      )}
      {installs.data && (
        <MotionList
          items={[...byDevice.entries()]}
          itemKey={([device]) => device}
          className="flex flex-col gap-4"
          empty={
            <EmptyState
              icon={Download}
              title={t("installs-empty")}
              description={t("installs-empty-hint")}
            />
          }
        >
          {([device, items]) => (
            <section aria-label={device} className="flex flex-col gap-2">
              <h2 className="font-semibold text-fg-muted">{device}</h2>
              <MotionList
                as="ul"
                items={items}
                itemKey={(install) => install.id}
                className="flex flex-col divide-y divide-border rounded-md border border-border bg-surface"
              >
                {(install) => <InstallRow install={install} />}
              </MotionList>
            </section>
          )}
        </MotionList>
      )}
    </section>
  );
}

function InstallRow({ install }: { install: RemoteInstall }) {
  const { locale, t } = useI18n();
  const client = useQueryClient();
  const remove = useMutation({
    mutationFn: () => api.cancelRemoteInstall(install.id),
    onSuccess: () => client.invalidateQueries({ queryKey: keys.installs }),
  });
  const state = STATES[install.state];
  const active = isActive(install);
  const fraction =
    install.total_bytes > 0 ? install.progress_bytes / install.total_bytes : undefined;
  return (
    <li className="flex flex-col gap-2 p-3">
      <div className="flex items-start gap-3">
        <div className="min-w-0 flex-1">
          <p className="truncate font-semibold text-fg">{install.game_title}</p>
          <p className="text-fg-muted text-xs">
            {install.drive_label} · {formatRelativeTime(locale, install.updated_at)}
          </p>
        </div>
        {/* A new state is a new badge, so it lands. */}
        <Badge key={install.state} tone={state.tone} icon={state.icon} className="land-in">
          {t(`installs-state-${install.state}`)}
        </Badge>
        <IconButton
          icon={active ? X : Trash2}
          size="sm"
          label={active ? t("installs-cancel") : t("installs-clear")}
          disabled={remove.isPending}
          onClick={() => remove.mutate()}
        />
      </div>
      {install.state === "downloading" && (
        <>
          <Progress
            value={fraction}
            label={t("installs-progress", { title: install.game_title })}
          />
          <p className="text-fg-muted text-xs tabular-nums">
            {t("installs-bytes", {
              done: formatBytes(locale, install.progress_bytes),
              total: formatBytes(locale, install.total_bytes),
            })}
          </p>
        </>
      )}
      {install.state === "failed" && install.error && (
        <p className="reveal-in text-danger text-sm">{install.error}</p>
      )}
      {remove.isError && (
        <p role="alert" className="reveal-in text-danger text-sm">
          {describeError(t, remove.error)}
        </p>
      )}
    </li>
  );
}
