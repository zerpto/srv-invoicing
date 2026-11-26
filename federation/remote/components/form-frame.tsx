import { Alert, Badge, DocumentPage } from "@zerpto/ui";
import type { ComponentProps, FormEventHandler, ReactNode } from "react";
import { useHost } from "../host";

/**
 * A create or edit page: the document page the draft will become, inside its form. The primary
 * action should be a submit button. Dialogs go beside it, not inside.
 */
export function FormFrame({
  onSubmit,
  error,
  main,
  ...page
}: Omit<ComponentProps<typeof DocumentPage>, "pills"> & {
  onSubmit: FormEventHandler<HTMLFormElement>;
  /** What the API said that belongs to no field. */
  error?: ReactNode;
}) {
  const { t } = useHost();
  return (
    <form noValidate onSubmit={onSubmit}>
      <DocumentPage
        {...page}
        pills={<Badge>{t.status.draft}</Badge>}
        main={
          <>
            {error && <Alert>{error}</Alert>}
            {main}
          </>
        }
      />
    </form>
  );
}
