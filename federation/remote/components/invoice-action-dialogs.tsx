import { ConfirmDialog } from "@zerpto/ui";
import { useState } from "react";
import { toast } from "sonner";
import { type AnyInvoice, confirmInvoice, type DocKind, voidInvoice } from "../api/invoices";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";

export type InvoiceAction = "post" | "void";

/**
 * The Post and Void confirmations of an invoice or bill, with their idempotency keys. Stays mounted
 * with the page, so a retry after an unknown outcome sends the same key.
 */
export function InvoiceActionDialogs({
  kind,
  id,
  invoice,
  action,
  onClose,
  refresh,
}: {
  kind: DocKind;
  id: string;
  invoice: AnyInvoice;
  action: InvoiceAction | null;
  onClose: () => void;
  refresh: () => Promise<void>;
}) {
  const { t } = useHost();
  const td = t.documents;
  const errorMessage = useErrorMessage();
  const [postKey, setPostKey] = useState(newIdempotencyKey);
  const [voidKey, setVoidKey] = useState(newIdempotencyKey);

  return (
    <>
      <ConfirmDialog
        open={action === "post"}
        onClose={onClose}
        title={td.postTitle(invoice.number)}
        description={td.postBody}
        confirmLabel={td.postSubmit}
        onConfirm={async () => {
          const result = await confirmInvoice(kind, id, postKey);
          if (!result.ok) {
            if (shouldRotateIdempotencyKey(result)) setPostKey(newIdempotencyKey());
            toast.error(errorMessage(result));
            // A 409 means it is no longer a draft: show what it is now.
            if (result.status === 409) await refresh();
            return false;
          }
          await refresh();
          toast.success(td.postedToast(invoice.number));
          return true;
        }}
      />
      <ConfirmDialog
        open={action === "void"}
        onClose={onClose}
        title={td.voidTitle(invoice.number)}
        description={td.voidBody}
        confirmLabel={td.voidSubmit}
        onConfirm={async () => {
          const result = await voidInvoice(kind, id, voidKey);
          if (!result.ok) {
            if (shouldRotateIdempotencyKey(result)) setVoidKey(newIdempotencyKey());
            toast.error(errorMessage(result));
            if (result.status === 409) await refresh();
            return false;
          }
          await refresh();
          toast.success(td.voidedToast(invoice.number));
          return true;
        }}
      />
    </>
  );
}
