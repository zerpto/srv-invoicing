import { DocCard } from "@zerpto/ui";
import type { BillPayment } from "../api/bill-chain";
import { useHost } from "../host";
import { useFormatDay, useFormatMoney } from "../lib/format";

/** The posted payments applied to this bill, oldest first, as the payment service lists them. */
export function BillPayments({ payments }: { payments: BillPayment[] }) {
  const { t } = useHost();
  const tb = t.bill;
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();

  return (
    <DocCard
      title={tb.payments}
      subtitle={payments.length > 0 ? tb.paymentCount(payments.length) : undefined}
      bodyClassName={payments.length === 0 ? undefined : ""}
    >
      {payments.length === 0 ? (
        <p className="text-sm text-zinc-500 dark:text-zinc-400">{tb.noPayments}</p>
      ) : (
        <ul className="divide-y divide-dashed divide-zinc-300 border-t border-zinc-200 dark:divide-white/15 dark:border-white/10">
          {payments.map(({ payment, amount }) => (
            <li
              key={payment.id}
              className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 gap-y-0.5 px-5 py-3 text-[13px] sm:grid-cols-[10rem_9rem_minmax(0,1fr)_auto]"
            >
              <span className="font-semibold tabular-nums">{formatDay(payment.paymentDate)}</span>
              <span className="text-zinc-600 dark:text-zinc-300">
                {payment.method ? tb.methods[payment.method] : tb.creditCard}
              </span>
              <span className="truncate font-mono text-xs text-zinc-500 dark:text-zinc-400">
                {payment.reference}
              </span>
              <span className="text-right font-semibold text-zinc-900 tabular-nums dark:text-white">
                {formatMoney(amount, payment.currency)}
              </span>
            </li>
          ))}
        </ul>
      )}
    </DocCard>
  );
}
