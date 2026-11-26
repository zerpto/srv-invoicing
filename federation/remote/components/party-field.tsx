import { ComboboxField, TextField } from "@zerpto/ui";
import { useMemo, useState } from "react";
import type { DocKind } from "../api/invoices";
import { useParty, usePartySearch } from "../api/lookups";
import { useHost } from "../host";
import { useDebouncedValue } from "../lib/use-debounced-value";

/**
 * Customer (AR) or vendor (AP) picker with server-side search over the partner service. `value` ""
 * means none (or "any" with `anyLabel`). When the partner list can't be had (refused, missing),
 * it falls back to a plain id input, so a document can still be saved.
 */
export function PartyField({
  kind,
  value,
  onChange,
  label,
  error,
  disabled,
  anyLabel,
  compact,
  autoFocus,
}: {
  kind: DocKind;
  value: string;
  onChange: (id: string) => void;
  label: string;
  error?: string;
  disabled?: boolean;
  /** Adds a leading "all" option that selects "" (list filters). */
  anyLabel?: string;
  compact?: boolean;
  autoFocus?: boolean;
}) {
  const { t } = useHost();
  const tk = t.kinds[kind];
  const [query, setQuery] = useState("");
  const q = useDebouncedValue(query.trim(), 250);
  const search = usePartySearch(kind, q);
  const selected = useParty(kind, value || undefined);

  const options = useMemo(
    () => [
      ...(anyLabel ? [{ value: "", label: anyLabel }] : []),
      ...(search.data ?? []).map((party) => ({
        value: party.id,
        label: party.name,
        description: party.code,
      })),
    ],
    [search.data, anyLabel],
  );

  if (search.isError && !search.data) {
    return (
      <TextField
        label={label}
        compact={compact}
        value={value}
        onChange={(event) => onChange(event.target.value.trim())}
        placeholder={kind === "ar" ? "cus-…" : "vnd-…"}
        hint={compact ? undefined : tk.partyIdHint}
        title={compact ? tk.partyIdHint : undefined}
        error={error}
        disabled={disabled}
        autoFocus={autoFocus}
      />
    );
  }

  const selectedOption = value
    ? selected.data
      ? { value, label: selected.data.name, description: selected.data.code }
      : // Not loaded yet, or not visible to this user: show the id.
        { value, label: selected.isError ? value : "…" }
    : anyLabel
      ? { value: "", label: anyLabel }
      : null;

  return (
    <ComboboxField
      label={label}
      value={value}
      onChange={onChange}
      options={options}
      selected={selectedOption}
      onSearch={setQuery}
      loading={search.isFetching}
      placeholder={tk.searchParty}
      emptyText={tk.noParty}
      error={error}
      disabled={disabled}
      compact={compact}
      autoFocus={autoFocus}
    />
  );
}

/** A customer or vendor id shown as its name; the id itself when the name can't be had. */
export function PartyName({ kind, id }: { kind: DocKind; id: string }) {
  const query = useParty(kind, id);
  if (query.data) return <>{query.data.name}</>;
  if (query.isError) return <span className="font-mono text-xs text-zinc-400">{id}</span>;
  return (
    <span className="inline-block h-3.5 w-24 animate-pulse rounded bg-zinc-200 align-middle dark:bg-white/10" />
  );
}
