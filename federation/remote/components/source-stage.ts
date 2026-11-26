import type { FlowDocument, FlowStage } from "@zerpto/ui";

export const idsOf = (ids: (string | null | undefined)[]) => [
  ...new Set(ids.flatMap((id) => (id ? [id] : []))),
];

/**
 * A flow bar step of another service's documents, the ones this document comes from. No source
 * (`ids` empty): an empty step. With a source that can't be shown whole (no permission, still
 * loading, or the read failed; `ids` is `undefined` when not even they are known): an unavailable
 * step, which claims nothing and links nowhere.
 */
export function sourceStage(
  step: Pick<FlowStage, "key" | "label" | "icon">,
  ids: string[] | undefined,
  find: (id: string) => FlowDocument | undefined,
): FlowStage {
  const documents = ids?.flatMap((id) => find(id) ?? []) ?? [];
  if (!ids || documents.length < ids.length) {
    return { ...step, state: "none", unavailable: true, documents: [] };
  }
  return {
    ...step,
    state: documents.length > 0 ? "done" : "none",
    documents,
    // Several documents open a menu instead.
    href: documents.length === 1 ? documents[0].href : undefined,
  };
}
