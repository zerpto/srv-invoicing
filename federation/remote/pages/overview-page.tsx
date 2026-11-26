import { DocumentTextIcon, LockClosedIcon } from "@heroicons/react/24/outline";
import { EmptyState, PageHeader, Section, TextLink } from "@zerpto/ui";
import { useHost } from "../host";
import { invoiceAccess } from "../permissions";
import { paths } from "../router";

/** `/invoicing`: the way to the lists this user may see. */
export function OverviewPage() {
  const { t, permissions } = useHost();
  const kinds = (["ar", "ap"] as const).filter((kind) => invoiceAccess(permissions, kind).read);

  return (
    <>
      <PageHeader title={t.title} description={t.description} />
      <Section.Wrapper>
        {kinds.length === 0 && (
          <Section>
            <EmptyState
              icon={LockClosedIcon}
              title={t.overview.noAccessTitle}
              description={t.overview.noAccessBody}
            />
          </Section>
        )}
        {kinds.map((kind) => (
          <Section key={kind}>
            <Section.Content className="flex flex-wrap items-center justify-between gap-4">
              <div className="flex min-w-0 items-start gap-3">
                <DocumentTextIcon aria-hidden="true" className="mt-0.5 size-5 text-zinc-400" />
                <div>
                  <p className="text-sm font-semibold text-zinc-900 dark:text-white">
                    {t.kinds[kind].title}
                  </p>
                  <p className="text-sm text-zinc-600 dark:text-zinc-400">
                    {t.kinds[kind].description}
                  </p>
                </div>
              </div>
              <TextLink href={paths.list(kind)} variant="secondary">
                {t.overview.open}
              </TextLink>
            </Section.Content>
          </Section>
        ))}
      </Section.Wrapper>
    </>
  );
}
