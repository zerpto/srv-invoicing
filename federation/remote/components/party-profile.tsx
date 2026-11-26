import { PartyLine } from "@zerpto/ui";
import { type DocKind, usePartyDocuments } from "../api/invoices";
import { useParty } from "../api/lookups";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { addressText, isOverdue, useFormatMoney } from "../lib/format";
import { SoonLink } from "./soon";

/**
 * The customer or vendor on one line, with a card of their tax id, payment terms and address and
 * what is open between you in `currency`. The party is read from the partner service and never kept
 * here; the open amounts are this service's own documents. When the party can't be read, a quiet
 * note says so.
 */
export function PartyProfile({
  kind,
  partyId,
  currency,
}: {
  kind: DocKind;
  partyId: string;
  currency: string;
}) {
  const { t } = useHost();
  const tp = t.party;
  const formatMoney = useFormatMoney();
  const { data: party, error } = useParty(kind, partyId);
  const documents = usePartyDocuments(kind, partyId);

  if (!party) {
    return (
      <p className="text-sm text-zinc-500 dark:text-zinc-400">
        {t.kinds[kind].party}: {error ? (error.status === 403 ? tp.noAccess : tp.unavailable) : "…"}
      </p>
    );
  }

  const open = documents.data?.filter(
    (doc) =>
      doc.currency === currency && (doc.status === "posted" || doc.status === "partially_paid"),
  );
  const total = (docs: NonNullable<typeof open>) =>
    docs.reduce((sum, doc) => sum + toUnits(doc.amountDue, 2), 0n);
  const outstanding = open && total(open);
  const overdue = open && total(open.filter(isOverdue));
  const money = (units: bigint) => formatMoney(fromUnits(units, 2), currency);

  const address = addressText(party.address);
  const days = party.paymentTermsDays;
  return (
    <PartyLine
      name={party.name}
      code={party.code}
      subtitle={party.code}
      phone={party.phone ?? undefined}
      email={party.email ?? undefined}
      facts={[
        ...(party.taxId ? [{ label: tp.taxId, value: party.taxId, mono: true }] : []),
        ...(typeof days === "number" ? [{ label: tp.paymentTerms, value: tp.days(days) }] : []),
        ...(address ? [{ label: tp.address, value: address }] : []),
      ]}
      stats={
        outstanding === undefined || overdue === undefined
          ? []
          : [
              { label: tp.outstanding, value: money(outstanding) },
              { label: tp.overdue, value: money(overdue), tone: "danger" as const },
            ]
      }
      alert={overdue ? tp.overdueChip(money(overdue)) : undefined}
      link={<SoonLink hint={t.soon.partyPageHint}>{tp.open[kind]}</SoonLink>}
    />
  );
}
