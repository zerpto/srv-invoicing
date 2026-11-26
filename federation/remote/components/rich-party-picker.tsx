import { Initials, RichPicker, type RichOption, TextField } from "@zerpto/ui";
import { useMemo } from "react";
import type { DocKind } from "../api/invoices";
import { useBaseCurrency, useParty, usePartyOptions } from "../api/lookups";
import { usePartyBalances } from "../api/party-balances";
import { useHost } from "../host";
import { isPositive } from "../lib/decimal";
import { useFormatMoney } from "../lib/format";

/**
 * The large picker of the customer (AR) or vendor (AP) a new document starts from: name, code,
 * terms and, from this service's own summaries, what they owe and what is overdue. The party list
 * is the partner service's; when it can't be read (refused, missing) the field falls back to a
 * plain id input, so a document can still be made.
 */
export function RichPartyPicker({
  kind,
  value,
  onChange,
  error,
  autoFocus,
  disabled,
}: {
  kind: DocKind;
  value: string;
  onChange: (id: string) => void;
  error?: string;
  autoFocus?: boolean;
  disabled?: boolean;
}) {
  const { t } = useHost();
  const tk = t.kinds[kind];
  const te = t.editor;
  const formatMoney = useFormatMoney();
  const base = useBaseCurrency().currency ?? "IDR";
  const parties = usePartyOptions(kind);
  const selected = useParty(kind, value || undefined);
  const balances = usePartyBalances(
    kind,
    (parties.data?.rows ?? []).map((party) => party.id),
  );

  const options = useMemo<RichOption[]>(() => {
    const rows = [...(parties.data?.rows ?? [])];
    // The chosen party is always listed, even when it is archived or past the pages read.
    if (selected.data && !rows.some((party) => party.id === selected.data.id)) {
      rows.unshift(selected.data);
    }
    return rows.map((party) => {
      const balance = balances.data?.get(party.id);
      const late = balance ? isPositive(balance.overdue) : false;
      const place = [party.address?.district, party.address?.province].filter(Boolean).join(", ");
      return {
        value: party.id,
        title: party.name,
        code: party.code,
        media: <Initials name={party.name} />,
        tag: late ? { label: te.pickerOverdue, tone: "warning" as const } : undefined,
        details: [
          place,
          typeof party.paymentTermsDays === "number"
            ? te.termsLine(party.paymentTermsDays, base)
            : "",
        ].filter(Boolean),
        stats: balance
          ? [
              { label: t.party.outstanding, value: formatMoney(balance.unpaid, base) },
              {
                label: t.party.overdue,
                value: formatMoney(balance.overdue, base),
                warning: late,
              },
            ]
          : undefined,
      };
    });
  }, [parties.data, selected.data, balances.data, te, t.party, base, formatMoney]);

  if (parties.isError && !parties.data) {
    return (
      <TextField
        label={tk.party}
        size="lg"
        value={value}
        onChange={(event) => onChange(event.target.value.trim())}
        placeholder={kind === "ar" ? "cus-…" : "vnd-…"}
        hint={tk.partyIdHint}
        error={error}
        disabled={disabled}
        autoFocus={autoFocus}
      />
    );
  }

  return (
    <RichPicker
      label={tk.party}
      value={value}
      onChange={onChange}
      options={options}
      placeholder={kind === "ar" ? te.customerPlaceholder : te.vendorPlaceholder}
      emptyText={kind === "ar" ? te.noCustomers : te.noVendors}
      error={error}
      disabled={disabled}
      autoFocus={autoFocus}
    />
  );
}
