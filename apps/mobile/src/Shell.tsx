import { cx, useT } from "@patina/ui";
import {
  Download,
  Library as LibraryIcon,
  type LucideIcon,
  Settings as SettingsIcon,
} from "lucide-react";
import { NavLink, Outlet } from "react-router";

const TABS: { to: string; label: string; icon: LucideIcon }[] = [
  { to: "/library", label: "nav-library", icon: LibraryIcon },
  { to: "/installs", label: "nav-installs", icon: Download },
  { to: "/settings", label: "nav-settings", icon: SettingsIcon },
];

/** The screen above, and the tabs at the bottom within thumb reach. */
export function Shell() {
  const t = useT();
  return (
    <div className="flex h-full flex-col">
      <main data-page className="min-h-0 flex-1 overflow-y-auto p-4">
        <Outlet />
      </main>
      <nav aria-label={t("nav-label")} className="border-border border-t bg-surface">
        <ul className="grid grid-cols-3">
          {TABS.map(({ to, label, icon: Icon }) => (
            <li key={to}>
              <NavLink
                to={to}
                className={({ isActive }) =>
                  cx(
                    "flex min-h-12 flex-col items-center justify-center gap-1 py-2 text-xs transition-colors duration-(--duration-fast) ease-standard outline-none focus-visible:ring-2 focus-visible:ring-focus",
                    isActive ? "text-accent" : "text-fg-muted",
                  )
                }
              >
                <Icon aria-hidden size={20} />
                {t(label)}
              </NavLink>
            </li>
          ))}
        </ul>
      </nav>
    </div>
  );
}
