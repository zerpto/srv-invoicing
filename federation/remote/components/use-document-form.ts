import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import {
  type AnyInvoice,
  confirmInvoice,
  createApInvoice,
  createArInvoice,
  type DocKind,
  invoicesPath,
  updateApInvoice,
  updateArInvoice,
} from "../api/invoices";
import { useCurrencies } from "../api/lookups";
import { invalidateResource } from "../api/query";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import {
  apInvoiceToBody,
  apInvoiceToUpdate,
  arInvoiceToBody,
  arInvoiceToUpdate,
  createInvoiceSchema,
  invoiceToValues,
  type InvoiceValues,
} from "../lib/invoice-form-values";
import { paths } from "../router";
import type { FileChange } from "./use-bill-shelf";

/**
 * The state and submission of an invoice or bill form: create or patch the draft, and for a bill's
 * "Post" confirm it right after.
 */
export function useDocumentForm({
  kind,
  original,
  initial: initialValues,
}: {
  kind: DocKind;
  /** The draft being edited, as it was opened: what changed is measured against this. */
  original?: AnyInvoice;
  initial?: InvoiceValues;
}) {
  const { t, navigate } = useHost();
  const td = t.documents;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const [initial] = useState<InvoiceValues>(
    () => initialValues ?? invoiceToValues(original as AnyInvoice),
  );
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const schema = useMemo(() => createInvoiceSchema(t.validation), [t]);
  const form = useForm<InvoiceValues>({ resolver: zodResolver(schema), defaultValues: initial });
  const backHref = original ? paths.detail(kind, original.id) : paths.list(kind);

  /** The stored draft, or null when it was refused (the error is then on the form). */
  async function store(
    values: InvoiceValues,
    file: FileChange = { kind: "keep" },
  ): Promise<AnyInvoice | null> {
    setFormError(null);
    let result;
    if (original) {
      const changes =
        kind === "ar"
          ? arInvoiceToUpdate(values, original)
          : {
              ...apInvoiceToUpdate(values, original),
              ...(file.kind === "set" && { documentId: file.documentId }),
              ...(file.kind === "clear" && { documentId: null }),
            };
      if (Object.keys(changes).length === 0) return original;
      result =
        kind === "ar"
          ? await updateArInvoice(original.id, changes)
          : await updateApInvoice(original.id, changes);
    } else {
      result =
        kind === "ar"
          ? await createArInvoice(arInvoiceToBody(values), key)
          : await createApInvoice(
              {
                ...apInvoiceToBody(values),
                ...(file.kind === "set" && { documentId: file.documentId }),
              },
              key,
            );
    }
    if (result.ok) return result.data;
    if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
    // PATCH answers 409 once the draft has been posted elsewhere.
    if (original && result.status === 409) {
      setFormError(t.errors.notEditable);
      return null;
    }
    setFormError(
      applyActionError(result, errorMessage(result), form.setError, {
        customer_id: "partyId",
        vendor_id: "partyId",
        vendor_invoice_number: "vendorInvoiceNumber",
        invoice_date: "invoiceDate",
        due_date: "dueDate",
        currency: "currency",
        notes: "notes",
        lines: "lines",
      }),
    );
    return null;
  }

  /** Saves, then posts when asked. A draft that can't be posted stays saved and is opened. */
  async function submit(values: InvoiceValues, post = false, file: FileChange = { kind: "keep" }) {
    if (file.kind === "failed") {
      setFormError(t.files.uploadFailed(errorMessage(file.error)));
      return;
    }
    const saved = await store(values, file);
    if (!saved) return;
    const posted = post ? await confirmInvoice(kind, saved.id, newIdempotencyKey()) : null;
    await invalidateResource(queryClient, invoicesPath(kind));
    if (posted && !posted.ok) {
      toast.error(t.form.postFailed(saved.number, errorMessage(posted)));
    } else if (posted) {
      toast.success(td.postedToast(saved.number));
    } else if (saved !== original) {
      toast.success((original ? td.draftUpdated : td.draftCreated)(saved.number));
    }
    navigate(paths.detail(kind, saved.id));
  }

  return { form, initial, formError, backHref, submit };
}

/** The currency list as options, always holding `chosen`. */
export function useCurrencyOptions(chosen: string) {
  const currencies = useCurrencies();
  return useMemo(() => {
    const options = currencies.map((c) => ({ value: c.code, label: `${c.code} · ${c.name}` }));
    return options.some((option) => option.value === chosen)
      ? options
      : [{ value: chosen, label: chosen }, ...options];
  }, [currencies, chosen]);
}
