import { FetchError, ResponseError, type ErrorErrorDetailsInner } from "@zerpto/sdk";

/** One problem of a failed validation (422): the request field at fault (null for the whole body). */
export type ErrorDetail = ErrorErrorDetailsInner;

/**
 * The raw error body, not parsed by the SDK, so snake_case. The spec is `{ error: { message,
 * request_id, details? } }` with no `code`: go by the HTTP status and `details`.
 */
type ErrorEnvelope = {
  error: {
    message: string;
    request_id?: string;
    details?: ErrorDetail[];
  };
};

/** Normalized failure. Branch on `status` (and `details`); show `useErrorMessage()` to users. */
export type ActionError = {
  ok: false;
  /** `network_error` when no answer came, otherwise `api_error`. */
  code: "network_error" | "api_error";
  /** The API's own message (English, may change). */
  message: string;
  status?: number;
  /** What was wrong, per request field (a 422). */
  details?: ErrorDetail[];
  retryAfter?: number;
};

export type ActionResult<T = undefined> = { ok: true; data: T } | ActionError;

function isErrorEnvelope(value: unknown): value is ErrorEnvelope {
  return (
    typeof value === "object" &&
    value !== null &&
    "error" in value &&
    typeof (value as ErrorEnvelope).error?.message === "string"
  );
}

function toActionError(body: unknown, response: Response): ActionError {
  const envelope = isErrorEnvelope(body) ? body.error : undefined;
  return {
    ok: false,
    code: "api_error",
    status: response.status,
    message: envelope?.message ?? "",
    details: envelope?.details?.length ? envelope.details : undefined,
    retryAfter: Number(response.headers.get("Retry-After")) || undefined,
  };
}

/**
 * The spec wraps every success response as `{ data, meta }`. The app sees the record itself, or
 * `{ data, pagination }` for a list.
 */
export type Unwrapped<T> = T extends { data: infer D; meta: infer M }
  ? D extends readonly unknown[]
    ? { data: D; pagination: M extends { pagination: infer P } ? P : undefined }
    : D
  : T;

function unwrap<T>(response: T): Unwrapped<T> {
  const body = response as { data?: unknown; meta?: { pagination?: unknown } } | null | undefined;
  if (body === null || typeof body !== "object" || !("data" in body) || !("meta" in body)) {
    return response as Unwrapped<T>;
  }
  return (
    Array.isArray(body.data) ? { data: body.data, pagination: body.meta?.pagination } : body.data
  ) as Unwrapped<T>;
}

/** Turns anything the SDK can throw into an `ActionError`. */
async function toFailure(cause: unknown): Promise<ActionError> {
  if (cause instanceof ResponseError) {
    const body: unknown = await cause.response
      .clone()
      .json()
      .catch(() => undefined);
    return toActionError(body, cause.response);
  }
  if (!(cause instanceof FetchError)) console.error("[api] request failed", cause);
  return { ok: false, code: "network_error", message: "" };
}

/** Runs an SDK call and normalizes success (unwrapped), API errors and network failures. */
export async function callApi<T>(send: () => Promise<T>): Promise<ActionResult<Unwrapped<T>>> {
  try {
    return { ok: true, data: unwrap(await send()) };
  } catch (cause) {
    return toFailure(cause);
  }
}

/** Like `callApi`, for TanStack Query: returns the unwrapped data and throws an `ActionError`. */
export async function queryApi<T>(send: () => Promise<T>): Promise<Unwrapped<T>> {
  const result = await callApi(send);
  if (!result.ok) throw result;
  return result.data;
}
