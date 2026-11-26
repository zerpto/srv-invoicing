import { CheckboxField } from "@zerpto/ui";

export type SourceOption = {
  id: string;
  number: string;
  meta: string;
  /** Right-aligned, already formatted. */
  value?: string;
};

/** The deliveries or goods receipts to make lines from, as a list of checkboxes. */
export function SourcePicker({
  legend,
  options,
  selected,
  onToggle,
  disabled,
  empty,
  error,
}: {
  legend: string;
  options: SourceOption[];
  selected: ReadonlySet<string>;
  onToggle: (id: string, checked: boolean) => void;
  disabled?: boolean;
  /** Shown instead of the list: nothing to pick, or why not yet. */
  empty: string;
  error?: string;
}) {
  return (
    <fieldset>
      <legend className="sr-only">{legend}</legend>
      {options.length === 0 ? (
        <p className="text-sm text-zinc-500 dark:text-zinc-400">{empty}</p>
      ) : (
        <ul className="divide-y divide-zinc-200 dark:divide-white/10">
          {options.map((option) => (
            <li key={option.id} className="flex items-center justify-between gap-4 py-2">
              <CheckboxField
                checked={selected.has(option.id)}
                onChange={(checked) => onToggle(option.id, checked)}
                disabled={disabled}
                label={
                  <span className="flex flex-wrap items-baseline gap-x-2">
                    <span className="font-mono font-medium">{option.number}</span>
                    <span className="text-xs text-zinc-500 dark:text-zinc-400">{option.meta}</span>
                  </span>
                }
              />
              {option.value && <span className="text-sm tabular-nums">{option.value}</span>}
            </li>
          ))}
        </ul>
      )}
      {error && (
        <p role="alert" className="text-danger-600 dark:text-danger-400 mt-1 text-sm">
          {error}
        </p>
      )}
    </fieldset>
  );
}
