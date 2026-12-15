import { AdminWorkspace } from "@eunomia/ui";
import React, { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { QueryClient } from "@tanstack/react-query";
import {
  createRootRouteWithContext,
  Navigate,
  Outlet,
  useNavigate,
  useRouterState,
} from "@tanstack/react-router";
import {
  Activity,
  LayoutDashboard,
  BadgeCheck,
  Loader2,
  ShieldCheck,
  KeyRound,
  // SlidersHorizontal,
  Users,
  Wallet,
} from "lucide-react";
import {
  AppShellHeader,
  QuickNavigation,
  walletShortcuts,
  AppShellSidebar,
  eunomiaLogoOrangeDark,
  eunomiaLogoOrangeLight,
  GeneralErrorComponent,
  HEIMDALL_BUBBLE_COLORS,
  loadSession,
  type NavGroup,
  ParticipantDirectoryProvider,
  type SessionUser,
  SidebarInset,
  SidebarProvider,
  signIn,
  signOut,
  SignInScreen,
  Toaster,
  UNAUTHORIZED_EVENT,
} from "@eunomia/ui";
import { LiveProvider, NotificationBell } from "@eunomia/ui/events";
import { EVENT_INVALIDATIONS, EventTopics, liveEventsUrl } from "@/lib/eventTopics";
import { useHeimdallDirectory } from "@/hooks/useHeimdallDirectory";
import { TestCertificateBanner } from "@/components/identity/IdentityCertificate";

// Dev only, as in ds-agent: a production build neither renders nor bundles the router devtools.
const TanStackRouterDevtools =
  import.meta.env.PROD || import.meta.env.VITE_ROUTER_DEVTOOLS !== "true"
    ? () => null
    : lazy(() =>
        import("@tanstack/router-devtools").then((m) => ({ default: m.TanStackRouterDevtools })),
      );

export const Route = createRootRouteWithContext<{
  queryClient: QueryClient;
}>()({
  component: RootComponent,
  errorComponent: GeneralErrorComponent,
  notFoundComponent: () => <Navigate to="/home" replace />,
});

/** `undefined` while asking the gateway; `null` when there is no session. */
type SessionState = SessionUser | null | undefined;

const DEV_SIGNED_OUT_KEY = "heimdall.dev.signed_out";

const FALLBACK_DEV_USER: SessionUser = {
  userId: "local-operator",
  username: "operator",
  role: "/admin",
  root: true,
};

export function HeimdallSignIn({ onSignIn }: { onSignIn: () => void }) {
  return (
    <SignInScreen
      title="Eunomia Heimdall Admin"
      description="Your session has ended or has not started. Sign in to access the console."
      tagline="Trusted identity & authority anchor for sovereign data spaces."
      pillars="GNAP GateKeeper • OID4VCI Issuer • OID4VP Verifier"
      logoSrc={eunomiaLogoOrangeLight}
      bubbleColors={HEIMDALL_BUBBLE_COLORS}
      bubbleClassName="from-[#0b0b1a] via-[#15101d] to-[#080814]"
      onSignIn={onSignIn}
    />
  );
}

function AuthenticatedShell({ user, onSignOut }: { user: SessionUser; onSignOut: () => void }) {
  const { resolveParticipant } = useHeimdallDirectory();
  const walletActive = import.meta.env.VITE_WALLET_ACTIVE !== "false";

  // Keep shortcuts and sidebar in sync with the enabled features.
  const navGroups: NavGroup[] = useMemo(
    () => [
      {
        title: "Authority",
        items: [
          { title: "Overview", url: "/admin/home", icon: LayoutDashboard },
          { title: "Participants", url: "/admin/participants", icon: Users },
          { title: "VC Requests", url: "/admin/requests", icon: ShieldCheck },
          { title: "Issued VCs", url: "/admin/issued", icon: BadgeCheck },
        ],
      },
      {
        title: "Agent",
        items: [
          ...(walletActive
            ? [
                {
                  title: "Wallet",
                  url: "/admin/wallet/info",
                  section: "/admin/wallet",
                  icon: Wallet,
                },
              ]
            : []),
          // { title: "Settings", url: "/admin/settings", icon: SlidersHorizontal },
          {
            title: "Keystore",
            url: "/admin/keystore/parameters",
            section: "/admin/keystore",
            icon: KeyRound,
          },
          { title: "Events", url: "/admin/events/feed", section: "/admin/events", icon: Activity },
        ],
      },
    ],
    [walletActive],
  );

  // The router path without its basepath, so the breadcrumb starts at the section as in ds-agent.
  const fullPath = useRouterState({ select: (s) => s.location.pathname });
  const path = fullPath.replace(/^\/admin(?=\/|$)/, "") || "/";
  useEffect(() => {
    const current = navGroups
      .flatMap((g) => g.items)
      .filter(
        (item) => fullPath === item.url || fullPath.startsWith((item.section ?? item.url) + "/"),
      )
      .sort((a, b) => b.url.length - a.url.length)[0];
    document.title = (current?.title ?? "Overview") + " · Eunomia Heimdall";
  }, [fullPath, navGroups]);

  return (
    <ParticipantDirectoryProvider value={resolveParticipant}>
      <LiveProvider transport="sse" url={liveEventsUrl} invalidations={EVENT_INVALIDATIONS}>
        <SidebarProvider>
          <AppShellSidebar
            productName="Heimdall"
            activePath={path === "/" ? "/admin/home" : fullPath}
            homeTo="/admin/home"
            navGroups={navGroups}
            logoOnDark={eunomiaLogoOrangeLight}
            logoOnLight={eunomiaLogoOrangeDark}
          />
          <SidebarInset>
            <AppShellHeader
              user={user}
              onSignOut={onSignOut}
              activePath={path}
              routeLabels={{
                requests: "VC Requests",
                issued: "Issued VCs",
                info: "Overview",
                did: "Identifiers (DID)",
                oidc4vp: "Present credentials",
                oidc4vci: "Receive credential",
              }}
              rightActionsSlot={
                <>
                  <QuickNavigation
                    groups={navGroups}
                    basepath="/admin"
                    shortcuts={walletActive ? walletShortcuts : []}
                  />
                  <NotificationBell topics={EventTopics} feedTo="/events/feed" />
                </>
              }
            />
            <AdminWorkspace>
              <TestCertificateBanner />
              <Outlet />
            </AdminWorkspace>
          </SidebarInset>
        </SidebarProvider>
        <Toaster richColors />

        <Suspense>
          <TanStackRouterDevtools />
        </Suspense>
      </LiveProvider>
    </ParticipantDirectoryProvider>
  );
}

function RootComponent() {
  const authDisabled = import.meta.env.VITE_AUTH_ENABLED === "false";
  const navigate = useNavigate();
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const isLoginRoute =
    pathname.replace(/\/$/, "") === "/admin/login" || pathname.replace(/\/$/, "") === "/login";

  const [user, setUser] = useState<SessionState>(undefined);

  useEffect(() => {
    let active = true;

    loadSession().then((resolved) => {
      if (!active) return;
      if (resolved) {
        const devSignedOut =
          resolved.userId === "system" && sessionStorage.getItem(DEV_SIGNED_OUT_KEY) === "1";
        setUser(devSignedOut ? null : resolved);
      } else if (authDisabled) {
        const devSignedOut = sessionStorage.getItem(DEV_SIGNED_OUT_KEY) === "1";
        setUser(devSignedOut ? null : FALLBACK_DEV_USER);
      } else {
        setUser(null);
      }
    });

    const handleUnauthorized = () => {
      if (!authDisabled) {
        setUser(null);
      }
    };
    window.addEventListener(UNAUTHORIZED_EVENT, handleUnauthorized);
    return () => {
      active = false;
      window.removeEventListener(UNAUTHORIZED_EVENT, handleUnauthorized);
    };
  }, [authDisabled]);

  const handleSignIn = useCallback(async () => {
    sessionStorage.removeItem(DEV_SIGNED_OUT_KEY);
    const resolved = await loadSession();
    if (resolved) {
      setUser(resolved);
      void navigate({ to: "/home", replace: true });
      return;
    }
    if (authDisabled) {
      setUser(FALLBACK_DEV_USER);
      void navigate({ to: "/home", replace: true });
      return;
    }
    signIn();
  }, [authDisabled, navigate]);

  const handleSignOut = useCallback(() => {
    if (user?.userId === "system" || authDisabled) {
      sessionStorage.setItem(DEV_SIGNED_OUT_KEY, "1");
      setUser(null);
      void navigate({ to: "/login", replace: true });
      return;
    }
    signOut("/admin/");
  }, [authDisabled, navigate, user]);

  if (user === undefined) {
    return (
      <div className="flex h-screen w-full items-center justify-center bg-background">
        <Loader2 className="h-8 w-8 animate-spin text-brand-sky" />
      </div>
    );
  }

  if (user === null || isLoginRoute) {
    return <HeimdallSignIn onSignIn={handleSignIn} />;
  }

  return <AuthenticatedShell user={user} onSignOut={handleSignOut} />;
}
