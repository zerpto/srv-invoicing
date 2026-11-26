import type { TableList } from "@zerpto/ui";

/**
 * The body of a card that holds a `DataTable` or an `EditableTable`: the cells take the card's
 * inset, and a frozen first column sticks at the card's edge (the card does not run under the
 * sidebar).
 */
export const TABLE_BODY =
  "overflow-hidden rounded-b-xl [--gutter:1.25rem] [--row-start:1.25rem] [--shell-rail:0px]";

/** Rows that are all loaded: nothing pending, no further pages. */
export function staticList<T>(rows: T[]): TableList<T> {
  return {
    rows,
    isPending: false,
    isError: false,
    error: null,
    refetch: () => {},
    hasNextPage: false,
    isFetchingNextPage: false,
    fetchNextPage: () => {},
  };
}
