import type { Item } from "@zerpto/sdk";
import { ComboboxField, TextField } from "@zerpto/ui";
import { useMemo, useState } from "react";
import { useItem, useItemSearch } from "../api/lookups";
import { useHost } from "../host";
import { useDebouncedValue } from "../lib/use-debounced-value";

/**
 * Item picker (inventory's `/v1/catalog/items`) with server-side search, for a line-item cell.
 * `onSelect` receives the full record to prefill the line. Without the item list it becomes a plain
 * id input: an item is optional on a line.
 */
export function ItemField({
  value,
  onChange,
  onSelect,
  disabled,
  title,
}: {
  value: string;
  onChange: (id: string) => void;
  onSelect?: (item: Item | null) => void;
  /** Shown but not changeable (an invoice line made from a delivery). */
  disabled?: boolean;
  /** Why it can't be changed, on hover. */
  title?: string;
}) {
  const { t } = useHost();
  const td = t.documents;
  const [query, setQuery] = useState("");
  const q = useDebouncedValue(query.trim(), 250);
  const search = useItemSearch(q);
  const selected = useItem(value || undefined);

  const options = useMemo(
    () => [
      { value: "", label: td.itemPlaceholder },
      ...(search.data ?? []).map((item) => ({
        value: item.id,
        label: item.name,
        description: item.sku,
      })),
    ],
    [search.data, td.itemPlaceholder],
  );

  if (search.isError && !search.data) {
    return (
      <TextField
        seamless
        label={td.itemIdLabel}
        title={title ?? td.itemIdHint}
        placeholder="itm-…"
        disabled={disabled}
        value={value}
        onChange={(event) => onChange(event.target.value.trim())}
      />
    );
  }

  const selectedOption = value
    ? {
        value,
        label: selected.data?.name ?? (selected.isError ? value : "…"),
        description: selected.data?.sku,
      }
    : { value: "", label: "" };

  return (
    <ComboboxField
      seamless
      disabled={disabled}
      label={td.item}
      value={value}
      onChange={(id) => {
        onChange(id);
        onSelect?.((search.data ?? []).find((item) => item.id === id) ?? null);
      }}
      options={options}
      selected={selectedOption}
      onSearch={setQuery}
      loading={search.isFetching}
      placeholder={td.itemPlaceholder}
      emptyText={td.noItem}
    />
  );
}
