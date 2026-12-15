import { createFileRoute, Outlet } from "@tanstack/react-router";
import { RouteTabs } from "@eunomia/ui";
import { PageLayout } from "@eunomia/ui";
import { PageHeader } from "@eunomia/ui";

const KeystoreLayout = () => {
  const tabs = [
    { label: "Parameters", to: "/keystore/parameters" },
    { label: "Secrets", to: "/keystore/secrets" },
    { label: "Configuration", to: "/keystore/config" },
  ];

  return (
    <PageLayout>
      <PageHeader
        title="Keystore"
        description="Heimdall's own parameters and secrets, and the configuration it runs with."
      />

      <RouteTabs tabs={tabs} />

      <Outlet />
    </PageLayout>
  );
};

export const Route = createFileRoute("/keystore")({
  component: KeystoreLayout,
});
