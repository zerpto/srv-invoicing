/**
 * How this extension shows something the design has and the API or the other services do not serve
 * yet: visible, but disabled, with a small "Soon" badge and a short title (hover text) saying what
 * it waits for. Use these and nothing else; hide a thing instead when leaving it out would not
 * confuse. `todo.md` lists every use and what unblocks it.
 */
import { Badge, Button, DocCard, DocFigure, TextField } from "@zerpto/ui";
import { useHost } from "../host";

/** The small "Soon" pill. */
export function SoonBadge() {
  const { t } = useHost();
  return <Badge className="shrink-0">{t.soon.badge}</Badge>;
}

/**
 * A link or button that leads somewhere not available yet (another service's page, an approval):
 * looks like a button, cannot be used. `hint` says why, in a tooltip.
 */
export function SoonButton({
  children,
  hint,
  icon: Icon,
  variant = "secondary",
}: {
  children: React.ReactNode;
  hint: string;
  icon?: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  variant?: "primary" | "secondary";
}) {
  return (
    // A disabled button shows no tooltip in some browsers: the span carries it.
    <span title={hint} className="inline-flex">
      <Button variant={variant} disabled aria-label={hint}>
        {Icon && <Icon aria-hidden="true" className="size-4" />}
        {children}
        <SoonBadge />
      </Button>
    </span>
  );
}

/** A text link into another service's page that has no route agreement yet. */
export function SoonLink({ children, hint }: { children: React.ReactNode; hint: string }) {
  return (
    <span
      title={hint}
      className="inline-flex items-center gap-1.5 text-zinc-500 dark:text-zinc-400"
    >
      {children}
      <SoonBadge />
    </span>
  );
}

/** A header figure whose number another service has to provide. */
export function SoonFigure({ label, hint }: { label: string; hint: string }) {
  return (
    <span title={hint} className="block min-w-0 opacity-70">
      <DocFigure label={label} value="—" note={<SoonBadge />} />
    </span>
  );
}

/** A card of the page that waits for data nobody serves yet: its heading, the badge and a note. */
export function SoonCard({ title, note }: { title: string; note: string }) {
  return (
    <DocCard title={title} actions={<SoonBadge />}>
      <p className="py-1 text-sm text-zinc-500 dark:text-zinc-400">{note}</p>
    </DocCard>
  );
}

/** A form field the contract has no place for yet: shown disabled, with the badge under it. */
export function SoonField({ label, hint }: { label: string; hint: string }) {
  return (
    <span title={hint} className="block">
      <TextField label={label} value="" disabled hint={<SoonBadge />} onChange={() => {}} />
    </span>
  );
}
