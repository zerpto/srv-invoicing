import { useHost } from "../host";

/** `search` with `key` set to `value`, or left out when `value` is the default. */
function withParam(path: string, search: string, key: string, value: string, fallback: string) {
  const params = new URLSearchParams(search);
  if (value === fallback) params.delete(key);
  else params.set(key, value);
  const query = params.toString();
  return query ? `${path}?${query}` : path;
}

/**
 * Like `useState` for a string filter, stored in `?key=` so a filtered list can be copied or linked
 * to. `allowed` rejects values the page doesn't know (they fall back to `fallback`). Other params
 * are kept, and the default is left out of the URL.
 */
export function useUrlParam<T extends string>(
  key: string,
  fallback: NoInfer<T>,
  allowed: readonly T[],
): [T, (value: T) => void] {
  const { path, search, navigate } = useHost();
  const raw = new URLSearchParams(search).get(key) as T | null;
  const value = raw && allowed.includes(raw) ? raw : fallback;
  const set = (next: T) =>
    navigate(withParam(path, search, key, next, fallback), { replace: true });
  return [value, set];
}

/** Like `useUrlParam` for free text (an id, a date): "" is the default and is left out. */
export function useUrlText(key: string): [string, (value: string) => void] {
  const { path, search, navigate } = useHost();
  const value = new URLSearchParams(search).get(key) ?? "";
  const set = (next: string) =>
    navigate(withParam(path, search, key, next.trim(), ""), { replace: true });
  return [value, set];
}
