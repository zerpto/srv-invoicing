import { DocCard, SegmentedControl, TextAreaField } from "@zerpto/ui";
import { useFormContext } from "react-hook-form";
import { useHost } from "../host";
import type { InvoiceValues } from "../lib/invoice-form-values";
import { TABLE_BODY } from "../lib/table";
import { type DeliveryLineInfo, LineItemsEditor } from "./line-items-editor";
import type { ReceiptLineInfo } from "../lib/match";
import type { DocKind } from "../api/invoices";

/** Whether a new document is made from posted source documents or typed in. */
export function SourceToggle({
  from,
  value,
  onChange,
}: {
  /** The label of the "from …" choice. */
  from: string;
  value: "source" | "direct";
  onChange: (value: "source" | "direct") => void;
}) {
  const { t } = useHost();
  return (
    <div className="flex items-center gap-2 text-sm text-zinc-500 dark:text-zinc-400">
      {t.form.source}
      <SegmentedControl
        label={t.form.source}
        size="sm"
        value={value}
        onChange={onChange}
        options={[
          { value: "source", label: from },
          { value: "direct", label: t.form.direct },
        ]}
      />
    </div>
  );
}

/** The editable lines in their card. */
export function LinesCard({
  kind,
  receiptLines,
  deliveryLines,
  allowEmpty,
  tolerance,
}: {
  kind: DocKind;
  /** The price tolerance in percent for the match chips. */
  tolerance?: string;
  receiptLines?: Map<string, ReceiptLineInfo>;
  deliveryLines?: Map<string, DeliveryLineInfo>;
  allowEmpty?: boolean;
}) {
  const { t } = useHost();
  return (
    <DocCard title={t.documents.lines} bodyClassName={TABLE_BODY}>
      <LineItemsEditor
        kind={kind}
        receiptLines={receiptLines}
        deliveryLines={deliveryLines}
        allowEmpty={allowEmpty}
        tolerance={tolerance}
      />
    </DocCard>
  );
}

export function NotesCard() {
  const { t } = useHost();
  const td = t.documents;
  const {
    register,
    formState: { errors },
  } = useFormContext<InvoiceValues>();
  return (
    <DocCard title={td.notes}>
      <TextAreaField
        label={td.notes}
        placeholder={td.notesPlaceholder}
        error={errors.notes?.message}
        {...register("notes")}
      />
      <p className="mt-2 text-xs text-zinc-500 dark:text-zinc-400">{td.draftNote}</p>
    </DocCard>
  );
}
