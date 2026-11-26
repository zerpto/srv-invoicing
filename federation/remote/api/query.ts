import { type QueryClient, useQuery, type UseQueryOptions } from "@tanstack/react-query";
import { queryApi, type ActionError, type Unwrapped } from "./result";

/**
 * TanStack Query over an SDK call. The key is `["get", path, request]`: `invalidateResource`
 * matches on the path, so pass the spec's path template (`/v1/inventory/warehouses/{id}`) even
 * though the SDK builds the URL. `data` is the unwrapped record or list; a failure is an
 * `ActionError` (check `status`).
 */
export function useApiQuery<R extends object, T>(
  path: string,
  request: R,
  send: (request: R) => Promise<T>,
  options?: Omit<UseQueryOptions<Unwrapped<T>, ActionError>, "queryKey" | "queryFn">,
) {
  return useQuery<Unwrapped<T>, ActionError>({
    queryKey: ["get", path, request],
    queryFn: () => queryApi(() => send(request)),
    ...options,
  });
}

/** Refreshes a resource everywhere it is cached: its list, its detail queries and below. */
export function invalidateResource(queryClient: QueryClient, path: string) {
  return queryClient.invalidateQueries({
    predicate: ({ queryKey }) => {
      const [method, key] = queryKey;
      return (
        method === "get" && typeof key === "string" && (key === path || key.startsWith(`${path}/`))
      );
    },
  });
}
