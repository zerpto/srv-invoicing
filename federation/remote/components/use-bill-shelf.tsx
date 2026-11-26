/**
 * The vendor's invoice file of a bill, on the shelves of `@zerpto/ui/attachments`: read only on the
 * view page, editable on the form. The invoicing API keeps one file per bill (`document_id`, from
 * `POST /v1/purchasing/invoice-documents`). A file picked on the form stays on this device until
 * the page's save uploads it.
 */
import { useQuery } from "@tanstack/react-query";
import {
  type Attachment,
  type EditableAttachment,
  useAttachments,
  useEditableAttachments,
} from "@zerpto/ui/attachments";
import { formatDate } from "@zerpto/ui/extension-kit";
import { useEffect, useState } from "react";
import { callApi, queryApi, type ActionError } from "../api/result";
import { sdk } from "../api/sdk";
import { useHost } from "../host";
import { newIdempotencyKey } from "../lib/forms";

export const FILE_KIND = "vendorInvoice";
const FILE_TYPES = ["application/pdf", "image/jpeg", "image/png"];
const MAX_BYTES = 10 * 1024 * 1024;

function formatSize(bytes: number, locale: string) {
  const megabytes = bytes >= 1024 * 1024;
  return new Intl.NumberFormat(locale === "id" ? "id-ID" : "en-GB", {
    style: "unit",
    unit: megabytes ? "megabyte" : "kilobyte",
    maximumFractionDigits: megabytes ? 1 : 0,
  }).format(megabytes ? bytes / (1024 * 1024) : Math.max(1, Math.round(bytes / 1024)));
}

/** GET /v1/purchasing/invoice-documents/{id}; idle without an id. */
function useSavedDocument(documentId: string | null | undefined) {
  return useQuery({
    queryKey: ["get", "/v1/purchasing/invoice-documents/{id}", { id: documentId }],
    queryFn: ({ signal }) =>
      queryApi(() => sdk.purchaseBills.getInvoiceDocument({ id: documentId ?? "" }, { signal })),
    enabled: Boolean(documentId),
    staleTime: 60_000,
    retry: false,
  });
}

function savedEntry(
  document: NonNullable<ReturnType<typeof useSavedDocument>["data"]>,
): EditableAttachment {
  return {
    id: document.id,
    kind: FILE_KIND,
    name: document.filename,
    size: document.size,
    mime: document.contentType,
    url: document.downloadUrl ?? "",
    by: "—",
    at: "",
    local: false,
  };
}

/** The file card of a bill's view page, and the preview to render after the page. */
export function useBillFileView(documentId: string | null | undefined) {
  const { t } = useHost();
  const saved = useSavedDocument(documentId);
  const files: Attachment[] = saved.data
    ? [
        {
          ...savedEntry(saved.data),
          at: saved.data.createdAt?.toISOString().slice(0, 10) ?? "",
          kindLabel: t.files.kind,
          kindShort: t.files.kind,
        },
      ]
    : [];
  const shelf = useAttachments(files, [{ kind: FILE_KIND, label: t.files.kind, need: "optional" }]);
  return {
    card: saved.isSuccess ? shelf.card : null,
    preview: shelf.preview,
    failed: saved.isError,
  };
}

type Entry = EditableAttachment & { file?: File };

/** What saving should do about the bill's `document_id`. */
export type FileChange =
  | { kind: "keep" }
  | { kind: "clear" }
  | { kind: "set"; documentId: string }
  | { kind: "failed"; error: ActionError };

/** The form's shelf. Call `upload()` before saving the bill and send what it returns. */
export function useBillFileForm(documentId: string | null | undefined) {
  const { t, locale } = useHost();
  const tf = t.files;
  const saved = useSavedDocument(documentId);
  const [files, setFiles] = useState<Entry[]>([]);
  const [removedSaved, setRemovedSaved] = useState(false);
  const [rejected, setRejected] = useState<string | null>(null);
  const [key] = useState(newIdempotencyKey);

  // The saved file comes in once; a file picked meanwhile stays.
  useEffect(() => {
    const data = saved.data;
    if (!data) return;
    setFiles((current) => (current.length > 0 ? current : [savedEntry(data)]));
  }, [saved.data]);

  const picked = files.find((file) => file.local);
  const hasFile = files.length > 0;

  const shelf = useEditableAttachments({
    title: tf.title,
    subtitle: [
      tf.count(files.length),
      !hasFile && tf.requiredMissing,
      picked && tf.waiting,
      saved.isError && tf.unavailable,
      rejected,
    ]
      .filter(Boolean)
      .join(" · "),
    files,
    rules: [{ kind: FILE_KIND, label: tf.kind, need: "required" }],
    accept: FILE_TYPES,
    maxBytes: MAX_BYTES,
    onAdd: (added) => {
      const file = added[0];
      if (!file) return;
      setRejected(null);
      // One file per bill: the new one takes the place of the first.
      if (files.some((other) => !other.local)) setRemovedSaved(true);
      for (const old of files) if (old.local) URL.revokeObjectURL(old.url);
      setFiles([
        {
          id: newIdempotencyKey(),
          kind: FILE_KIND,
          name: file.name,
          size: file.size,
          mime: file.type,
          url: URL.createObjectURL(file),
          by: tf.notUploaded,
          at: new Date().toISOString().slice(0, 10),
          local: true,
          file,
        },
      ]);
    },
    onRemove: (id) => {
      const gone = files.find((file) => file.id === id);
      if (!gone) return;
      if (gone.local) URL.revokeObjectURL(gone.url);
      else setRemovedSaved(true);
      setFiles((current) => current.filter((file) => file.id !== id));
    },
    onKindChange: () => {},
    onReject: (names) => setRejected(tf.rejected(names.join(", "))),
    formatSize: (bytes) => formatSize(bytes, locale),
    formatDay: (day) => formatDate(day, locale),
    labels: {
      noKind: tf.noKind,
      kind: tf.kind,
      choose: tf.choose,
      notUploaded: tf.notUploaded,
      dropOrBrowse: tf.dropOrBrowse,
      dropHere: tf.dropHere,
      limits: tf.limits,
      add: tf.add,
      open: tf.open,
      remove: tf.remove,
      missing: tf.missing,
    },
  });

  /** Uploads a picked file (POST /v1/purchasing/invoice-documents) and says what to save. */
  async function upload(): Promise<FileChange> {
    if (!picked?.file) return removedSaved && !hasFile ? { kind: "clear" } : { kind: "keep" };
    const result = await callApi(() =>
      sdk.purchaseBills.uploadInvoiceDocument({ file: picked.file as File, idempotencyKey: key }),
    );
    return result.ok
      ? { kind: "set", documentId: result.data.id }
      : { kind: "failed", error: result };
  }

  return { card: shelf.card, preview: shelf.preview, hasFile, upload };
}
