import { Badge } from "@zerpto/ui";
import type { InvoiceStatus } from "../api/invoices";
import { useHost } from "../host";

const tones = {
  draft: "neutral",
  posted: "brand",
  partially_paid: "warning",
  paid: "success",
  void: "neutral",
} as const;

export function StatusBadge({ status }: { status: InvoiceStatus }) {
  const { t } = useHost();
  return <Badge tone={tones[status]}>{t.status[status]}</Badge>;
}
