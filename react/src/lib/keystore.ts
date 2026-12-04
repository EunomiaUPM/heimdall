/** The JSON-LD context of the keystore's entries. */
export const KEYSTORE_CONTEXT = "https://w3id.org/eunomia/v1/keystore-context.jsonld" as const;

/** A save that met a newer version: the keystore's "Version conflict", the runtime config's
 *  "changed meanwhile". */
export const isConflict = (err: unknown): boolean =>
  /version conflict|changed meanwhile/i.test(err instanceof Error ? err.message : String(err ?? ""));
