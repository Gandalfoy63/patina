import type { DepotGame } from "@patina/bindings/DepotGame";
import type { Device } from "@patina/bindings/Device";
import type { MobileError } from "@patina/bindings/MobileError";
import type { MobileStatus } from "@patina/bindings/MobileStatus";
import type { NewRemoteInstall } from "@patina/bindings/NewRemoteInstall";
import type { RemoteInstall } from "@patina/bindings/RemoteInstall";
import { invoke } from "@tauri-apps/api/core";

function isMobileError(value: unknown): value is MobileError {
  return typeof value === "object" && value !== null && "code" in value && "detail" in value;
}

/** Wraps a failed command so TanStack Query sees an `Error` that keeps the code. */
export class CompanionError extends Error {
  readonly code: MobileError["code"];

  constructor(error: MobileError) {
    super(error.detail);
    this.code = error.code;
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (isMobileError(error)) throw new CompanionError(error);
    throw error instanceof Error ? error : new Error(String(error));
  }
}

export const api = {
  getStatus: () => call<MobileStatus>("get_status"),
  linkDepot: (link: string) => call<MobileStatus>("link_depot", { link }),
  unlinkDepot: () => call<void>("unlink_depot"),
  listGames: () => call<DepotGame[]>("list_games"),
  listDevices: () => call<Device[]>("list_devices"),
  wakeDevice: (keyId: number) => call<void>("wake_device", { keyId }),
  listRemoteInstalls: () => call<RemoteInstall[]>("list_remote_installs"),
  queueRemoteInstall: (request: NewRemoteInstall) =>
    call<RemoteInstall>("queue_remote_install", { request }),
  cancelRemoteInstall: (installId: number) => call<void>("cancel_remote_install", { installId }),
};

export const keys = {
  status: ["status"] as const,
  games: ["games"] as const,
  devices: ["devices"] as const,
  installs: ["installs"] as const,
};
