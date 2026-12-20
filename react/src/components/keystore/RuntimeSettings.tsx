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
import { BadgeCheck, FileKey, Landmark, Plus, RotateCcw, Save, ShieldCheck, X } from "lucide-react";

/** A credential asked for: a type, any one of several, or `one_of` options (each needs all its types). */
type VcRequirement = string | string[] | { one_of: (string | string[])[] };

type ClhConfig = {
  label_level: string;
  engine_version: string;
  rules_version: string;
  validated_criteria: string;
};

/** Which services of the EU trusted lists are trust anchors. */
type TrustListConfig = {
  enabled: boolean;
  lotl_url: string;
  countries: string[];
  providers: string[];
  service_types: string[];
};

/** The sections that change at runtime; the label only for whoever issues it. */
type Sections = {
  cert: {
    is_cert_allowed: boolean;
    auto_approve_cert: boolean;
    mode?: "light" | "strict";
    revocation_unknown?: "refuse" | "accept";
  };
  requested_vcs: { vcs_requested: VcRequirement[] };
  clearing_house?: ClhConfig;
  trust_list?: TrustListConfig;
};

/** What `/trust/eu-list` keeps: the lists last read and the anchors taken from them. */
type StoredTrustList = {
  fetchedAt: string;
  lists: { country: string; sequence: number | null; issued: string | null; anchors: number }[];
  anchors: unknown[];
};

/** What `GET /keystore/live/{section}` answers: the value in use and, once saved, its version. */
type SectionView = { value: unknown; version: number | null };

/** Every section, and the version of each one saved here. */
type LiveView = { value: Sections; versions: Record<string, number | null> };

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

const readSection = (name: string) => call<SectionView>(`${URL}/${name}`, { method: "GET" });

const withSection = (view: LiveView, name: string, section: SectionView): LiveView => ({
  value: { ...view.value, [name]: section.value },
  versions: { ...view.versions, [name]: section.version },
});

/** `GET /keystore/live` names the sections this heimdall has. */
async function readAll(): Promise<LiveView> {
  const names = await call<string[]>(URL, { method: "GET" });
  const sections = await Promise.all(names.map(readSection));
  return names.reduce(
    (view, name, i) => withSection(view, name, sections[i]),
    { value: {}, versions: {} } as LiveView,
  );
}

/** The settings that change without a restart (`{api}/keystore/live`), as a form. */
export const RuntimeSettings = () => {
  const [view, setView] = useState<LiveView | null>(null);
  const [draft, setDraft] = useState<Sections | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = () =>
    readAll()
      .then((data) => {
        setView(data);
        setDraft(structuredClone(data.value));
      })
      .catch((err) => setError(err instanceof Error ? err.message : "The settings could not be read"));

  useEffect(() => {
    load();
  }, []);

  const changedSections = (Object.keys(draft ?? {}) as (keyof Sections)[]).filter(
    (name) => !same(draft?.[name], view?.value[name]),
  );

  /** Saves each changed section over the version loaded (`over`, to save over newer ones). */
  const save = async (over: LiveView["versions"] = view?.versions ?? {}) => {
    if (!draft || !view) return;
    setIsSaving(true);
    let current = view;
    try {
      for (const name of changedSections) {
        const saved = await call<SectionView>(`${URL}/${name}`, {
          method: "PUT",
          data: { value: draft[name], expectedVersion: over[name] ?? null },
        });
        current = withSection(current, name, saved);
        setView(current);
      }
      setDraft(structuredClone(current.value));
      toast.success("Settings saved");
    } catch (err) {
      const message = err instanceof Error ? err.message : "";
      if (/changed meanwhile/i.test(message)) {
        toast.error("It changed meanwhile", {
          description: "Someone saved it after you opened it.",
          duration: 20000,
          action: {
            label: "Save anyway",
            onClick: async () => save((await readAll()).versions),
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

  const changed = changedSections.length > 0;
  const savedHere = Object.entries(view?.versions ?? {}).filter(([, version]) => version !== null);
  const set = <K extends keyof Sections>(key: K, value: Sections[K]) =>
    draft && setDraft({ ...draft, [key]: value });
  const setClh = (patch: Partial<ClhConfig>) =>
    draft?.clearing_house && set("clearing_house", { ...draft.clearing_house, ...patch });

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
                  {savedHere.length > 0
                    ? `Saved here: ${savedHere.map(([name, version]) => `${name} (version ${version})`).join(", ")}.`
                    : "Still the ones of the config file."}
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
                hint="An EU qualified certificate of an organisation (seal or representative) whose chain reaches a trust anchor: the EU trusted lists below, or /trust/anchors in Keystore → Parameters. Otherwise any certificate within its dates is accepted and why it is not trusted is only logged."
                onChange={(on) => set("cert", { ...draft.cert, mode: on ? "strict" : "light" })}
              />
              <Toggle
                checked={draft.cert.revocation_unknown === "accept"}
                disabled={!draft.cert.is_cert_allowed || draft.cert.mode !== "strict"}
                label="Strict: accept it when revocation cannot be checked"
                hint="Revocation is asked to the issuer (OCSP, else its CRL). Off, a certificate whose issuer does not answer is refused; a revoked one always is."
                onChange={(on) => set("cert", { ...draft.cert, revocation_unknown: on ? "accept" : "refuse" })}
              />
            </Section>

            {draft.trust_list && (
              <TrustListSection value={draft.trust_list} onChange={(v) => set("trust_list", v)} />
            )}

            <Section
              icon={ShieldCheck}
              title="Credentials asked to participants"
              text="What a participant must present to heimdall."
            >
              <Requirements
                value={draft.requested_vcs.vcs_requested}
                onChange={(v) => set("requested_vcs", { vcs_requested: v })}
              />
            </Section>

            {draft.clearing_house && (
              <Section icon={BadgeCheck} title="Label" text="What the labels heimdall issues say.">
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                  <Field label="Level">
                    <Input
                      value={draft.clearing_house.label_level}
                      onChange={(e) => setClh({ label_level: e.target.value })}
                    />
                  </Field>
                  <Field label="Engine version">
                    <Input
                      value={draft.clearing_house.engine_version}
                      onChange={(e) => setClh({ engine_version: e.target.value })}
                    />
                  </Field>
                  <Field label="Rules version">
                    <Input
                      value={draft.clearing_house.rules_version}
                      onChange={(e) => setClh({ rules_version: e.target.value })}
                    />
                  </Field>
                </div>
                <Field label="Validated criteria" hint="URL of the criterion in the Compliance Document.">
                  <Input
                    value={draft.clearing_house.validated_criteria}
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
  <div className="p-4 rounded-2xl border border-line bg-surface-1 shadow-xs space-y-3">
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
    {hint && <p className="text-2xs text-muted-foreground">{hint}</p>}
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
      <span className="block text-2xs text-muted-foreground">{hint}</span>
    </span>
  </label>
);

/** The anchors from the EU trusted lists: the filter, and what was read last. */
const TrustListSection = ({ value, onChange }: { value: TrustListConfig; onChange: (v: TrustListConfig) => void }) => {
  const [stored, setStored] = useState<StoredTrustList | null>(null);
  useEffect(() => {
    call<{ value: StoredTrustList }>("/keystore/system/parameters/trust/eu-list", { method: "GET" })
      .then((p) => setStored(p.value))
      .catch(() => setStored(null));
  }, []);
  const set = (patch: Partial<TrustListConfig>) => onChange({ ...value, ...patch });
  return (
    <Section
      icon={Landmark}
      title="Trust anchors from the EU trusted lists"
      text="The certification authorities the lists give as qualified and granted. Read daily and on each change here."
    >
      <Toggle
        checked={value.enabled}
        label="Take anchors from the trusted lists"
        hint="Off, only the anchors set by hand (/trust/anchors) count."
        onChange={(on) => set({ enabled: on })}
      />
      {value.enabled && (
        <>
          <Field label="Countries" hint="As the EU list names them: ES, FR, DE… (Greece is EL).">
            <Tags value={value.countries} upper onChange={(countries) => set({ countries })} placeholder="ES" />
          </Field>
          <Field label="Providers" hint="Part of their name in the list, e.g. FNMT-RCM. Empty, all of them.">
            <Tags value={value.providers} onChange={(providers) => set({ providers })} placeholder="FNMT-RCM" />
          </Field>
          <Field label="Service types" hint="CA/QC: authorities issuing qualified certificates.">
            <Tags value={value.service_types} upper onChange={(service_types) => set({ service_types })} placeholder="CA/QC" />
          </Field>
          <Field label="List of trusted lists (LOTL)">
            <Input className="font-mono text-xs" value={value.lotl_url} onChange={(e) => set({ lotl_url: e.target.value })} />
          </Field>
          <p className="text-2xs text-muted-foreground">
            {stored
              ? `${stored.anchors.length} anchors · ${stored.lists
                  .map((l) => `${l.country} list ${l.sequence ?? "?"} of ${l.issued ? new Date(l.issued).toLocaleDateString() : "?"}`)
                  .join(", ")} · read ${new Date(stored.fetchedAt).toLocaleString()}`
              : "Not read yet."}{" "}
            The signature of the lists is not checked yet: the download over HTTPS is trusted.
          </p>
        </>
      )}
    </Section>
  );
};

/** A list of short values as chips, added with Enter. */
const Tags = ({
  value,
  onChange,
  placeholder,
  upper,
}: {
  value: string[];
  onChange: (v: string[]) => void;
  placeholder?: string;
  upper?: boolean;
}) => {
  const [text, setText] = useState("");
  const add = () => {
    const t = upper ? text.trim().toUpperCase() : text.trim();
    if (t && !value.includes(t)) onChange([...value, t]);
    setText("");
  };
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {value.map((t) => (
        <TypeChip key={t} type={t} onRemove={() => onChange(value.filter((x) => x !== t))} />
      ))}
      <Input
        className="h-7 w-32 text-xs"
        value={text}
        placeholder={placeholder}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            add();
          }
        }}
        onBlur={add}
      />
    </div>
  );
};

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
        <div key={i} className="flex flex-wrap items-center gap-2 rounded-xl border border-line p-2">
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
