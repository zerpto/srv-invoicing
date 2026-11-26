import { ExtensionScope, SegmentedControl, SwitchField, UiProvider } from "@zerpto/ui";
import type { ExtensionLocale } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { BASE_ROUTE, EXTENSION_KEY } from "../extension";
import { permissionKeys } from "../permissions";
import Routes from "../Routes";
import { mockApiFetch } from "./mock-api";
import { MockLink, navigate, useLocation } from "./mock-router";

/** The other extensions' keys the document screens ask about, to show their whole chains. */
const CHAIN_PERMISSIONS = [
  "zerpto.fulfillment.purchasing.read",
  "zerpto.order.purchasing.read",
  "zerpto.fulfillment.sales.read",
  "zerpto.order.sales.read",
  "zerpto.payment.ar.read",
  "zerpto.payment.ar.manage",
  "zerpto.payment.ap.read",
  "zerpto.payment.ap.manage",
];

/** Stands in for the web app: the provider, the extension scope and the props of `./Routes`. */
export function MockHost() {
  const { path, search } = useLocation();
  const [locale, setLocale] = useState<ExtensionLocale>("en");
  const [dark, setDark] = useState(false);

  useEffect(() => {
    if (path === "/") navigate(BASE_ROUTE, { replace: true });
  }, [path]);
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    document.documentElement.lang = locale;
  }, [dark, locale]);

  return (
    <UiProvider locale={locale} Link={MockLink}>
      <header className="flex flex-wrap items-center gap-4 border-b border-zinc-200 px-(--gutter) py-2 dark:border-white/10">
        <SegmentedControl
          size="sm"
          label="Language"
          value={locale}
          onChange={setLocale}
          options={[
            { value: "en", label: "EN" },
            { value: "id", label: "ID" },
          ]}
        />
        <SwitchField label="Dark" checked={dark} onChange={setDark} />
      </header>
      <main className="px-(--gutter) pb-6">
        <ExtensionScope name={EXTENSION_KEY}>
          <Routes
            path={path}
            search={search}
            locale={locale}
            // Every permission the screens expect from the manifest, and the chain's.
            permissions={[...permissionKeys, ...CHAIN_PERMISSIONS]}
            navigate={navigate}
            Link={MockLink}
            apiFetch={mockApiFetch}
          />
        </ExtensionScope>
      </main>
    </UiProvider>
  );
}
