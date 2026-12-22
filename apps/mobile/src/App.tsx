import { I18nProvider, Skeleton } from "@patina/ui";
import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { createHashRouter, Navigate, RouterProvider } from "react-router";
import { QueryError } from "./ErrorMessage";
import { BUNDLES } from "./i18n/bundles";
import { api, keys } from "./lib/ipc";
import { Shell } from "./Shell";
import { Installs } from "./screens/Installs";
import { Library } from "./screens/Library";
import { LinkDepot } from "./screens/LinkDepot";
import { Settings } from "./screens/Settings";

const queryClient = new QueryClient({
  defaultOptions: { queries: { retry: 1, staleTime: 15_000 } },
});

const router = createHashRouter([
  {
    element: <Shell />,
    children: [
      { index: true, element: <Navigate to="/library" replace /> },
      { path: "library", element: <Library /> },
      { path: "installs", element: <Installs /> },
      { path: "settings", element: <Settings /> },
    ],
  },
]);

/** The link screen until a Depot answers with this phone's key, then the tabs. */
function Root() {
  const status = useQuery({ queryKey: keys.status, queryFn: api.getStatus });
  if (status.isPending) {
    return (
      <div className="flex flex-col gap-3 p-4">
        <Skeleton className="h-10" />
        <Skeleton className="h-40" />
      </div>
    );
  }
  if (status.isError) {
    return <QueryError error={status.error} onRetry={() => void status.refetch()} />;
  }
  if (!status.data.is_linked) return <LinkDepot />;
  return <RouterProvider router={router} />;
}

export function App() {
  return (
    <I18nProvider bundles={BUNDLES} language="system">
      <QueryClientProvider client={queryClient}>
        <Root />
      </QueryClientProvider>
    </I18nProvider>
  );
}
