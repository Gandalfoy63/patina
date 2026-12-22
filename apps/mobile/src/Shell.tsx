import { cx, EASE_OUT_SOFT, isMotionReduced, SelectionMark, useT } from "@patina/ui";
import {
  Download,
  Library as LibraryIcon,
  type LucideIcon,
  Settings as SettingsIcon,
} from "lucide-react";
import { useLayoutEffect, useRef } from "react";
import { NavLink, Outlet, useLocation } from "react-router";

const TABS: { to: string; label: string; icon: LucideIcon }[] = [
  { to: "/library", label: "nav-library", icon: LibraryIcon },
  { to: "/installs", label: "nav-installs", icon: Download },
  { to: "/settings", label: "nav-settings", icon: SettingsIcon },
];

const SLIDE_MS = 250;
const SLIDE_PX = 32;

/** Slides each screen in from the side its tab is on. */
function useTabSlide(tab: number) {
  const mainRef = useRef<HTMLElement>(null);
  const shownTab = useRef(tab);
  useLayoutEffect(() => {
    const from = shownTab.current;
    shownTab.current = tab;
    const screen = mainRef.current?.firstElementChild;
    // -1 is the redirect to the first tab when the app opens.
    if (from === tab || from < 0 || tab < 0 || !screen || isMotionReduced()) return;
    // The screen moves as one: what is on it now skips the shared entrance,
    // and what loads later still rises in.
    for (const child of screen.children) {
      if (child instanceof HTMLElement && child.tagName !== "DIALOG")
        child.style.animation = "none";
    }
    const distance = tab > from ? SLIDE_PX : -SLIDE_PX;
    screen.animate([{ opacity: 0, transform: `translateX(${distance}px)` }, {}], {
      duration: SLIDE_MS,
      easing: EASE_OUT_SOFT,
    });
  }, [tab]);
  return mainRef;
}

/** The screen above, and the tabs at the bottom within thumb reach. */
export function Shell() {
  const t = useT();
  const { pathname } = useLocation();
  const tab = TABS.findIndex(({ to }) => pathname.startsWith(to));
  const mainRef = useTabSlide(tab);
  return (
    <div className="flex h-full flex-col">
      <main
        ref={mainRef}
        data-page
        className="min-h-0 flex-1 overflow-y-auto overflow-x-hidden p-4"
      >
        <Outlet />
      </main>
      <nav
        aria-label={t("nav-label")}
        className="fade-in relative border-border border-t bg-surface"
      >
        <ul data-selection-track className="relative grid grid-cols-3">
          {TABS.map(({ to, label, icon: Icon }) => (
            <li key={to}>
              <NavLink
                to={to}
                className={({ isActive }) =>
                  cx(
                    "group relative flex min-h-12 flex-col items-center justify-center gap-1 py-2 text-xs transition-colors duration-(--duration-fast) ease-standard outline-none focus-visible:ring-2 focus-visible:ring-focus",
                    isActive ? "text-accent" : "text-fg-muted",
                  )
                }
              >
                {({ isActive }) => (
                  <>
                    {isActive && (
                      <SelectionMark axis="x" className="inset-x-0 top-0 h-0.5 bg-accent" />
                    )}
                    <Icon
                      aria-hidden
                      size={20}
                      className="transition-[scale] duration-(--duration-fast) ease-standard group-active:scale-90"
                    />
                    {t(label)}
                  </>
                )}
              </NavLink>
            </li>
          ))}
        </ul>
      </nav>
    </div>
  );
}
