import { customInstance as uiCustomInstance, type CustomInstanceOptions } from "@eunomia/ui";

export {
  setApiGatewayBase,
  getApiGatewayBase,
  UNAUTHORIZED_EVENT,
  type RequestConfig,
  type CustomInstanceOptions,
  type ErrorType,
  type BodyType,
} from "@eunomia/ui";

/** An action the agent refused or failed, with the reason in its body. */
export class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly data: unknown,
  ) {
    super(reasonOf(data) ?? `The request failed (HTTP ${status})`);
  }
}

/** The first of `details`, `message` or `error`; a peer's body passed on in `details` is read in
 *  turn. */
function reasonOf(data: unknown): string | undefined {
  const body = (data ?? {}) as { details?: unknown; message?: unknown; error?: unknown };
  const reason = [body.details, body.message, body.error].find(
    (r): r is string => typeof r === "string" && r !== "",
  );
  if (reason?.startsWith("{")) {
    try {
      return reasonOf(JSON.parse(reason)) ?? reason;
    } catch {
      return reason;
    }
  }
  return reason;
}

/** `@eunomia/ui`'s client, declared here so orval can read the mutator's signature. An action
 *  (not a GET) that fails throws an {@link HttpError}; reads keep the status to check. */
export const customInstance = async <T>(url: string, options?: CustomInstanceOptions): Promise<T> => {
  const res = await uiCustomInstance<T>(url, options);
  const { status, data } = res as unknown as { status: number; data: unknown };
  const method = (options?.method ?? "GET").toUpperCase();
  if (method !== "GET" && (status < 200 || status >= 300)) {
    throw new HttpError(status, data);
  }
  return res;
};
