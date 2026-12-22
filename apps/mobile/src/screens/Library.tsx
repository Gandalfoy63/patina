import type { DepotGame } from "@patina/bindings/DepotGame";
import {
  Button,
  Dialog,
  EmptyState,
  Field,
  formatBytes,
  Input,
  Select,
  Skeleton,
  useI18n,
} from "@patina/ui";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ChevronRight,
  CircleAlert,
  Download,
  Gamepad2,
  Monitor,
  Power,
  Search,
} from "lucide-react";
import { useMemo, useState } from "react";
import { useNavigate } from "react-router";
import { describeError, QueryError } from "../ErrorMessage";
import { api, keys } from "../lib/ipc";

const SKELETON_ROWS = 6;

/** The Depot's games this person may install, by title. */
export function Library() {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<DepotGame | null>(null);
  const games = useQuery({ queryKey: keys.games, queryFn: api.listGames });
  const shown = useMemo(() => {
    const needle = query.trim().toLocaleLowerCase();
    const all = [...(games.data ?? [])].sort((left, right) =>
      left.title.localeCompare(right.title),
    );
    return needle ? all.filter((game) => game.title.toLocaleLowerCase().includes(needle)) : all;
  }, [games.data, query]);
  return (
    <section aria-labelledby="library-heading" className="flex flex-col gap-4">
      <h1 id="library-heading" className="font-semibold text-fg text-xl">
        {t("library-title")}
      </h1>
      <div className="relative">
        <Search
          aria-hidden
          size={16}
          className="-translate-y-1/2 pointer-events-none absolute top-1/2 left-3 text-fg-subtle"
        />
        <Input
          type="search"
          value={query}
          placeholder={t("library-search")}
          className="pl-9"
          aria-label={t("library-search")}
          onChange={(event) => setQuery(event.target.value)}
        />
      </div>
      {games.isPending && (
        <div className="flex flex-col gap-2">
          {Array.from({ length: SKELETON_ROWS }, (_, index) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: fixed placeholders
            <Skeleton key={index} className="h-14" />
          ))}
        </div>
      )}
      {games.isError && <QueryError error={games.error} onRetry={() => void games.refetch()} />}
      {games.data && shown.length === 0 && (
        <EmptyState
          icon={Gamepad2}
          title={query ? t("library-no-match") : t("library-empty")}
          description={query ? undefined : t("library-empty-hint")}
        />
      )}
      {shown.length > 0 && (
        <ul className="flex flex-col divide-y divide-border rounded-md border border-border bg-surface">
          {shown.map((game) => (
            <li key={game.id}>
              <GameRow game={game} onOpen={() => setPicked(game)} />
            </li>
          ))}
        </ul>
      )}
      <InstallDialog game={picked} onClose={() => setPicked(null)} />
    </section>
  );
}

function GameRow({ game, onOpen }: { game: DepotGame; onOpen: () => void }) {
  const { locale, t } = useI18n();
  return (
    <button
      type="button"
      onClick={onOpen}
      className="flex min-h-14 w-full items-center gap-3 px-3 py-2 text-left outline-none transition-colors duration-(--duration-fast) ease-standard hover:bg-surface-hover active:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus"
    >
      <span className="min-w-0 flex-1">
        <span className="block truncate font-semibold text-fg">{game.title}</span>
        <span className="block text-fg-muted text-xs">
          {t(`platform-${game.platform}`)} ·{" "}
          <span className="tabular-nums">{formatBytes(locale, game.size_bytes)}</span>
        </span>
      </span>
      <ChevronRight aria-hidden size={16} className="text-fg-subtle" />
    </button>
  );
}

function InstallDialog({ game, onClose }: { game: DepotGame | null; onClose: () => void }) {
  const { t } = useI18n();
  return (
    <Dialog
      isOpen={game !== null}
      title={game?.title ?? ""}
      closeLabel={t("action-close")}
      onClose={onClose}
    >
      {game && <InstallForm game={game} onDone={onClose} />}
    </Dialog>
  );
}

function InstallForm({ game, onDone }: { game: DepotGame; onDone: () => void }) {
  const { locale, t } = useI18n();
  const client = useQueryClient();
  const navigate = useNavigate();
  const devices = useQuery({ queryKey: keys.devices, queryFn: api.listDevices });
  const [deviceId, setDeviceId] = useState<string>("");
  const [driveId, setDriveId] = useState<string>("");
  const device =
    devices.data?.find((item) => String(item.key_id) === deviceId) ?? devices.data?.[0];
  const drive = device?.drives.find((item) => item.id === driveId) ?? device?.drives[0];
  const install = useMutation({
    mutationFn: () => {
      if (!device || !drive) throw new Error("no device");
      return api.queueRemoteInstall({
        device_key_id: device.key_id,
        game_id: game.id,
        drive_id: drive.id,
      });
    },
    onSuccess: async () => {
      await client.invalidateQueries({ queryKey: keys.installs });
      onDone();
      void navigate("/installs");
    },
  });
  if (devices.isPending) return <Skeleton className="h-72" />;
  if (devices.isError) {
    return <QueryError error={devices.error} onRetry={() => void devices.refetch()} />;
  }
  if (!device) {
    return (
      <EmptyState icon={Monitor} title={t("install-no-pc")} description={t("install-no-pc-hint")} />
    );
  }
  const isTooSmall = drive !== undefined && drive.free_bytes < game.size_bytes;
  return (
    <form
      className="fade-in flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        install.mutate();
      }}
    >
      <p className="text-fg-muted">
        {t(`platform-${game.platform}`)} ·{" "}
        <span className="tabular-nums">{formatBytes(locale, game.size_bytes)}</span>
      </p>
      <Field label={t("install-pc")}>
        {(id) => (
          <Select
            id={id}
            value={String(device.key_id)}
            onChange={(value) => {
              setDeviceId(value);
              setDriveId("");
            }}
            options={devices.data.map((item) => ({
              value: String(item.key_id),
              label: item.name,
            }))}
          />
        )}
      </Field>
      {device.can_wake && <WakeButton keyId={device.key_id} />}
      {device.drives.length === 0 ? (
        <p className="text-fg-muted">{t("install-no-drive")}</p>
      ) : (
        <Field label={t("install-drive")}>
          {(id) => (
            <Select
              id={id}
              value={drive?.id ?? ""}
              onChange={setDriveId}
              options={device.drives.map((item) => ({
                value: item.id,
                label: t("install-drive-option", {
                  label: item.label,
                  free: formatBytes(locale, item.free_bytes),
                }),
              }))}
            />
          )}
        </Field>
      )}
      {isTooSmall && (
        <p className="reveal-in flex items-start gap-2 text-warning">
          <CircleAlert aria-hidden size={16} className="mt-0.5 shrink-0" />
          {t("install-too-small")}
        </p>
      )}
      <p className="text-fg-muted text-sm">{t("install-hint")}</p>
      {install.isError && (
        <p role="alert" className="reveal-in text-danger">
          {describeError(t, install.error)}
        </p>
      )}
      <Button
        type="submit"
        variant="primary"
        icon={Download}
        isLoading={install.isPending}
        disabled={!drive || isTooSmall}
      >
        {t("install-action")}
      </Button>
    </form>
  );
}

/** The Depot wakes the PC, so the install can start now. */
function WakeButton({ keyId }: { keyId: number }) {
  const { t } = useI18n();
  const wake = useMutation({ mutationFn: () => api.wakeDevice(keyId) });
  return (
    <div className="flex flex-col gap-2">
      <Button
        type="button"
        variant="secondary"
        icon={Power}
        isLoading={wake.isPending}
        onClick={() => wake.mutate()}
      >
        {t("install-wake")}
      </Button>
      {wake.isSuccess && (
        <p role="status" className="reveal-in text-fg-muted text-sm">
          {t("install-wake-sent")}
        </p>
      )}
      {wake.isError && (
        <p role="alert" className="reveal-in text-danger">
          {describeError(t, wake.error)}
        </p>
      )}
    </div>
  );
}
