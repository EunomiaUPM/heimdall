import { createFileRoute, redirect } from "@tanstack/react-router";
// import Settings from "@/pages/Settings";

/** Settings moved into Keystore → Config → Live. */
export const Route = createFileRoute("/settings")({
  // component: Settings,
  beforeLoad: () => {
    throw redirect({ to: "/keystore/config" });
  },
});
