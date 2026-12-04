import { useEffect, useState } from "react";
import { toast } from "sonner";
import {
  Badge,
  Button,
  Checkbox,
  Input,
  Label,
  customInstance,
} from "@eunomia/ui";
import { BadgeCheck, FileKey, Plus, RotateCcw, Save, ShieldCheck, X } from "lucide-react";

/** A credential asked for: a type, any one of several, or `one_of` options (each needs all its types). */
type VcRequirement = string | string[] | { one_of: (string | string[])[] };

type ClhConfig = {
  label_level: string;
  engine_version: string;
  rules_version: string;
  validated_criteria: string;
};

/** What changes at runtime in heimdall (`HeimdallLive`). */
type HeimdallLive = {
  cert: { is_cert_allowed: boolean; auto_approve_cert: boolean; mode?: "light" | "strict" };
  vcs_requested: VcRequirement[];
  clh_config: ClhConfig | null;
};

/** What `GET /keystore/live` answers: the values in use and, once saved, their version. */
type LiveView = { value: HeimdallLive; version: number | null };

const URL = "/keystore/live";

/** Types the agents know, offered while typing. */
const KNOWN_TYPES = [
  "DataSpaceParticipant",
  "DataSpacePremium",
  "gx:LegalPerson",
  "gx:Issuer",
  "gx:VatID",
  "gx:LeiCode",
  "gx:TaxID",
  "gx:EORI",
  "gx:EUID",
  "gx:LocalRegistrationNumber",
  "gx:CountryCompanyNumber",
  "gx:LabelCredential",
  "gx:ParticipantComplianceCredential",
];

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** `@eunomia/ui`'s client answers errors too: this throws their reason. */
async function call<T>(url: string, options?: Parameters<typeof customInstance>[1]): Promise<T> {
  const res = await customInstance<{ status: number; data: unknown }>(url, options);
  if (res.status < 200 || res.status >= 300) {
    const body = (res.data ?? {}) as { details?: string | null; message?: string | null };
    throw new Error(body.details || body.message || `HTTP ${res.status}`);
  }
  return res.data as T;
}

/** The settings that change without a restart (`{api}/keystore/live`), as a form. */
export const RuntimeSettings = () => {
  const [view, setView] = useState<LiveView | null>(null);
  const [draft, setDraft] = useState<HeimdallLive | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = () =>
    call<LiveView>(URL, { method: "GET" })
      .then((data) => {
        setView(data);
        setDraft(structuredClone(data.value));
      })
      .catch((err) => setError(err instanceof Error ? err.message : "The settings could not be read"));

  useEffect(() => {
    load();
  }, []);

  /** Saves over `expectedVersion` (the one loaded, unless saving over a newer one). */
  const save = async (expectedVersion: number | null = view?.version ?? null) => {
    if (!draft) return;
    setIsSaving(true);
    try {
      const saved = await call<LiveView>(URL, { method: "PUT", data: { value: draft, expectedVersion } });
      setView(saved);
      setDraft(structuredClone(saved.value));
      toast.success(`Settings saved (version ${saved.version})`);
    } catch (err) {
      const message = err instanceof Error ? err.message : "";
      if (/changed meanwhile/i.test(message)) {
        toast.error("It changed meanwhile", {
          description: "Someone saved it after you opened it.",
          duration: 20000,
          action: {
            label: "Save anyway",
            onClick: async () => save((await call<LiveView>(URL, { method: "GET" })).version),
          },
          cancel: { label: "Reload", onClick: () => load() },
        });
      } else {
        toast.error(message || "The settings were not saved");
      }
    } finally {
      setIsSaving(false);
    }
  };

  const changed = view !== null && draft !== null && !same(draft, view.value);
  const set = <K extends keyof HeimdallLive>(key: K, value: HeimdallLive[K]) =>
    draft && setDraft({ ...draft, [key]: value });
  const setClh = (patch: Partial<ClhConfig>) =>
    draft?.clh_config && set("clh_config", { ...draft.clh_config, ...patch });

  return (
      <div className="w-full space-y-4">
        {error && <p className="text-sm text-destructive">{error}</p>}
        {view && draft && (
          <>
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <p className="text-sm font-semibold">Runtime settings</p>
                <p className="text-xs text-muted-foreground">
                  They apply at once, without a restart.{" "}
                  {view.version ? `Saved, version ${view.version}.` : "Still the ones of the config file."}
                </p>
              </div>
              <div className="flex gap-2">
                {changed && <Badge variant="outline">unsaved changes</Badge>}
                <Button
                  variant="outline"
                  size="sm"
                  disabled={!changed || isSaving}
                  onClick={() => setDraft(structuredClone(view.value))}
                >
                  <RotateCcw className="mr-1 h-3.5 w-3.5" />
                  Undo
                </Button>
                <Button size="sm" disabled={!changed || isSaving} onClick={() => save()}>
                  <Save className="mr-1 h-3.5 w-3.5" />
                  Save
                </Button>
              </div>
            </div>

            <Section
              icon={FileKey}
              title="Certificates in GNAP"
              text="Clients that come with a certificate instead of credentials."
            >
              <Toggle
                checked={draft.cert.is_cert_allowed}
                label="Accept a certificate"
                hint="A client may identify itself with its X.509 certificate."
                onChange={(on) =>
                  set("cert", { ...draft.cert, is_cert_allowed: on, auto_approve_cert: on && draft.cert.auto_approve_cert })
                }
              />
              <Toggle
                checked={draft.cert.auto_approve_cert}
                disabled={!draft.cert.is_cert_allowed}
                label="Approve it without an operator"
                hint="Otherwise the grant waits in VC Requests."
                onChange={(on) => set("cert", { ...draft.cert, auto_approve_cert: on })}
              />
              <Toggle
                checked={draft.cert.mode === "strict"}
                disabled={!draft.cert.is_cert_allowed}
                label="Strict: only from a trust anchor"
                hint="Its chain has to reach a trust anchor (Keystore → Parameters, /trust/anchors). Otherwise any certificate within its dates is accepted and the chain is only logged."
                onChange={(on) => set("cert", { ...draft.cert, mode: on ? "strict" : "light" })}
              />
            </Section>

            <Section
              icon={ShieldCheck}
              title="Credentials asked to participants"
              text="What a participant must present to heimdall."
            >
              <Requirements value={draft.vcs_requested} onChange={(v) => set("vcs_requested", v)} />
            </Section>

            {draft.clh_config && (
              <Section icon={BadgeCheck} title="Label" text="What the labels heimdall issues say.">
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                  <Field label="Level">
                    <Input
                      value={draft.clh_config.label_level}
                      onChange={(e) => setClh({ label_level: e.target.value })}
                    />
                  </Field>
                  <Field label="Engine version">
                    <Input
                      value={draft.clh_config.engine_version}
                      onChange={(e) => setClh({ engine_version: e.target.value })}
                    />
                  </Field>
                  <Field label="Rules version">
                    <Input
                      value={draft.clh_config.rules_version}
                      onChange={(e) => setClh({ rules_version: e.target.value })}
                    />
                  </Field>
                </div>
                <Field label="Validated criteria" hint="URL of the criterion in the Compliance Document.">
                  <Input
                    value={draft.clh_config.validated_criteria}
                    onChange={(e) => setClh({ validated_criteria: e.target.value })}
                  />
                </Field>
              </Section>
            )}
          </>
        )}
      </div>
  );
};

const Section = ({
  icon: Icon,
  title,
  text,
  children,
}: {
  icon: React.ComponentType<{ className?: string }>;
  title: string;
  text: string;
  children: React.ReactNode;
}) => (
  <div className="p-4 rounded-2xl border border-ink/10 bg-card/60 shadow-xs space-y-3">
    <div className="flex items-start gap-2">
      <Icon className="mt-0.5 h-4 w-4 text-primary" />
      <div>
        <p className="text-sm font-semibold">{title}</p>
        <p className="text-xs text-muted-foreground">{text}</p>
      </div>
    </div>
    {children}
  </div>
);

const Field = ({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) => (
  <div className="space-y-1">
    <Label className="text-xs font-medium">{label}</Label>
    {children}
    {hint && <p className="text-[11px] text-muted-foreground">{hint}</p>}
  </div>
);

const Toggle = ({
  checked,
  disabled,
  label,
  hint,
  onChange,
}: {
  checked: boolean;
  disabled?: boolean;
  label: string;
  hint: string;
  onChange: (on: boolean) => void;
}) => (
  <label className={`flex items-start gap-2 ${disabled ? "opacity-50" : ""}`}>
    <Checkbox
      className="mt-0.5"
      checked={checked}
      disabled={disabled}
      onCheckedChange={(on) => onChange(on === true)}
    />
    <span>
      <span className="block text-sm">{label}</span>
      <span className="block text-[11px] text-muted-foreground">{hint}</span>
    </span>
  </label>
);

const TypeChip = ({ type, onRemove }: { type: string; onRemove?: () => void }) => (
  <span className="inline-flex items-center gap-1 rounded-full border border-primary/30 bg-primary/10 px-2 py-0.5 text-xs font-mono">
    {type}
    {onRemove && (
      <button type="button" onClick={onRemove} className="opacity-60 hover:opacity-100" aria-label={`Remove ${type}`}>
        <X className="h-3 w-3" />
      </button>
    )}
  </span>
);

/** The credentials asked for: one row each, with its types as chips. */
const Requirements = ({ value, onChange }: { value: VcRequirement[]; onChange: (v: VcRequirement[]) => void }) => {
  const [text, setText] = useState("");
  const replace = (i: number, req: VcRequirement | null) =>
    onChange(req === null ? value.filter((_, j) => j !== i) : value.map((r, j) => (j === i ? req : r)));

  /** One type, or several separated by commas as "any one of them". */
  const add = () => {
    const types = text.split(",").map((t) => t.trim()).filter(Boolean);
    if (types.length === 0) return;
    onChange([...value, types.length === 1 ? types[0] : types]);
    setText("");
  };

  return (
    <div className="space-y-2">
      {value.length === 0 && <p className="text-xs text-muted-foreground">Nothing is asked.</p>}
      {value.map((req, i) => (
        <div key={i} className="flex flex-wrap items-center gap-2 rounded-xl border border-ink/10 p-2">
          {typeof req === "string" ? (
            <TypeChip type={req} />
          ) : Array.isArray(req) ? (
            <>
              <span className="text-xs text-muted-foreground">Any one of</span>
              {req.map((t, k) => (
                <TypeChip
                  key={t}
                  type={t}
                  onRemove={
                    req.length > 1
                      ? () => {
                          const rest = req.filter((_, n) => n !== k);
                          replace(i, rest.length === 1 ? rest[0] : rest);
                        }
                      : undefined
                  }
                />
              ))}
            </>
          ) : (
            <>
              <span className="text-xs text-muted-foreground">One of these options</span>
              {req.one_of.map((option, k) => (
                <span key={k} className="inline-flex items-center gap-1">
                  {k > 0 && <span className="text-xs text-muted-foreground">or</span>}
                  {(Array.isArray(option) ? option : [option]).map((t, n) => (
                    <span key={t} className="inline-flex items-center gap-1">
                      {n > 0 && <span className="text-xs text-muted-foreground">+</span>}
                      <TypeChip type={t} />
                    </span>
                  ))}
                </span>
              ))}
            </>
          )}
          <button
            type="button"
            onClick={() => replace(i, null)}
            className="ml-auto text-muted-foreground hover:text-destructive"
            aria-label="Remove this credential"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      ))}
      <div className="flex gap-2">
        <Input
          list="vc-types"
          value={text}
          placeholder="gx:LegalPerson, or several separated by commas for any one of them"
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
        />
        <datalist id="vc-types">
          {KNOWN_TYPES.map((t) => (
            <option key={t} value={t} />
          ))}
        </datalist>
        <Button variant="outline" size="sm" onClick={add} disabled={!text.trim()}>
          <Plus className="mr-1 h-3.5 w-3.5" />
          Add
        </Button>
      </div>
    </div>
  );
};
