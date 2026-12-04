import { useEffect, useState } from "react";
import { toast } from "sonner";
import {
  Badge,
  Button,
  Card,
  CardContent,
  PageHeader,
  PageLayout,
  Textarea,
  customInstance,
} from "@eunomia/ui";
import { RotateCcw, Save } from "lucide-react";
import { IdentityCertificateCard } from "@/components/identity/IdentityCertificate";

/** What `GET /keystore/live` answers: the values in use and, once saved, their version. */
type LiveView = { value: Record<string, unknown>; version: number | null };

const URL = "/keystore/live";

/** The settings that change without a restart (`{api}/keystore/live`), edited as JSON. */
const Settings = () => {
  const [view, setView] = useState<LiveView | null>(null);
  const [text, setText] = useState("");
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = () =>
    customInstance<{ status: number; data: LiveView }>(URL, { method: "GET" })
      .then((res) => {
        if (res.status !== 200) {
          setError(`The settings could not be read (HTTP ${res.status})`);
          return;
        }
        setView(res.data);
        setText(JSON.stringify(res.data.value, null, 2));
      })
      .catch(() => setError("The settings could not be read"));

  useEffect(() => {
    load();
  }, []);

  /** Saves over `expectedVersion` (the one loaded, unless saving over a newer one). */
  const save = async (expectedVersion: number | null = view?.version ?? null) => {
    let value: unknown;
    try {
      value = JSON.parse(text);
    } catch {
      toast.error("Not valid JSON");
      return;
    }
    setIsSaving(true);
    try {
      const res = await customInstance<{ status: number; data: unknown }>(URL, {
        method: "PUT",
        data: { value, expectedVersion },
      });
      if (res.status < 200 || res.status >= 300) {
        const body = (res.data ?? {}) as { details?: string | null; message?: string | null };
        throw new Error(body.details || body.message || `HTTP ${res.status}`);
      }
      const saved = res.data as LiveView;
      setView(saved);
      setText(JSON.stringify(saved.value, null, 2));
      toast.success(`Settings saved (version ${saved.version})`);
    } catch (err) {
      const message = err instanceof Error ? err.message : "";
      if (/changed meanwhile/i.test(message)) {
        toast.error("It changed meanwhile", {
          description: "Someone saved it after you opened it.",
          duration: 20000,
          action: {
            label: "Save anyway",
            onClick: async () => {
              const res = await customInstance<{ status: number; data: LiveView }>(URL, { method: "GET" });
              if (res.status === 200) save(res.data.version);
            },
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

  const changed = view !== null && text !== JSON.stringify(view.value, null, 2);

  return (
    <PageLayout>
      <PageHeader
        title="Settings"
        description="What changes at once, without a restart: certificates in GNAP, the credentials asked to participants and what the label says. The rest of the configuration needs one."
      />
      <IdentityCertificateCard />
      <Card>
        <CardContent className="space-y-3 pt-6">
          {error ? (
            <p className="text-sm text-destructive">{error}</p>
          ) : (
            <>
              <div className="flex items-center justify-between gap-3">
                <Badge variant="outline">
                  {view?.version ? `version ${view.version}` : "from the config file"}
                </Badge>
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={!changed || isSaving}
                    onClick={() => view && setText(JSON.stringify(view.value, null, 2))}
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
              <Textarea
                className="font-mono text-xs min-h-96"
                value={text}
                onChange={(e) => setText(e.target.value)}
                spellCheck={false}
              />
            </>
          )}
        </CardContent>
      </Card>
    </PageLayout>
  );
};

export default Settings;
