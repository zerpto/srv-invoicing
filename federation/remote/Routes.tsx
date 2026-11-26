import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { PageContainer } from "@zerpto/ui";
import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { Toaster } from "sonner";
import { setApiFetch } from "./api/sdk";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { InvoiceDetailPage } from "./pages/invoice-detail-page";
import { InvoiceFormPage } from "./pages/invoice-form-page";
import { InvoicesPage } from "./pages/invoices-page";
import { NotFoundPage } from "./pages/not-found-page";
import { OverviewPage } from "./pages/overview-page";
import { matchRoute } from "./router";
import "./styles.css";

/** One client per mount: the host remounts the extension when the workspace changes. */
function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 60_000,
        // Network and 5xx errors get one retry; a 4xx answer is final.
        retry: (failureCount, error) => {
          const status = (error as { status?: number } | null)?.status;
          return failureCount < 1 && (status === undefined || status >= 500);
        },
      },
    },
  });
}

/** Follows the host's `dark` class. */
function useDarkMode() {
  const [dark, setDark] = useState(() => document.documentElement.classList.contains("dark"));
  useEffect(() => {
    const root = document.documentElement;
    const observer = new MutationObserver(() => setDark(root.classList.contains("dark")));
    observer.observe(root, { attributes: true, attributeFilter: ["class"] });
    return () => observer.disconnect();
  }, []);
  return dark;
}

function Screen({ path, search }: { path: string; search: string }) {
  const route = matchRoute(path);
  switch (route.page) {
    case "overview":
      return (
        <PageContainer>
          <OverviewPage />
        </PageContainer>
      );
    case "list":
      return <InvoicesPage kind={route.kind} />;
    case "new":
      // Keyed by the query too: following another create link starts the form again.
      return <InvoiceFormPage key={`new-${route.kind}${search}`} kind={route.kind} />;
    case "edit":
      return (
        <InvoiceFormPage
          key={`edit-${route.kind}-${route.id}`}
          kind={route.kind}
          invoiceId={route.id}
        />
      );
    case "detail":
      return (
        <InvoiceDetailPage key={`${route.kind}-${route.id}`} kind={route.kind} id={route.id} />
      );
    default:
      return (
        <PageContainer>
          <NotFoundPage />
        </PageContainer>
      );
  }
}

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  setApiFetch(props.apiFetch);
  const [queryClient] = useState(createQueryClient);
  const dark = useDarkMode();
  const t = messages[props.locale];
  const { path, search, locale, permissions, navigate, Link } = props;

  return (
    <HostProvider value={{ path, search, locale, permissions, navigate, Link, t }}>
      <QueryClientProvider client={queryClient}>
        <Screen path={path} search={search} />
        <Toaster position="top-center" richColors closeButton theme={dark ? "dark" : "light"} />
      </QueryClientProvider>
    </HostProvider>
  );
}
