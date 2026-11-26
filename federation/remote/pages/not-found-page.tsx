import { MagnifyingGlassIcon } from "@heroicons/react/24/outline";
import { EmptyState, TextLink } from "@zerpto/ui";
import { useHost } from "../host";
import { paths } from "../router";

export function NotFoundPage() {
  const { t } = useHost();
  return (
    <EmptyState
      icon={MagnifyingGlassIcon}
      title={t.notFoundTitle}
      description={t.notFoundBody}
      action={
        <TextLink href={paths.overview} variant="secondary">
          {t.back}
        </TextLink>
      }
    />
  );
}
