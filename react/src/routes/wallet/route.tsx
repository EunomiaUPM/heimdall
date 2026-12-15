import { AdminWallet, customInstance } from "@eunomia/ui";
import { createFileRoute, Outlet } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

function WalletRouteLayout() {
  const queryClient = useQueryClient();
  // Same query keys as @eunomia/ui's WalletLayout, so its views refresh alike.
  const { data, isPending } = useQuery({
    queryKey: ["wallet-is-linked"],
    queryFn: () =>
      customInstance<{ status: number; data: unknown }>("/wallet/is-linked", {
        method: "GET",
      }),
  });
  const link = useMutation({
    mutationFn: () => customInstance("/wallet/link", { method: "POST" }),
    onSuccess: async () => {
      toast.success("Wallet linked");
      await queryClient.invalidateQueries({ queryKey: ["wallet-is-linked"] });
      await queryClient.invalidateQueries({ queryKey: ["wallet-info-custom"] });
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : "Failed to link wallet"),
  });
  const raw = data?.data;
  const linked =
    data?.status === 200 &&
    (typeof raw === "boolean"
      ? raw
      : typeof raw === "object" && raw !== null && "linked" in raw
        ? Boolean((raw as { linked: unknown }).linked)
        : true);

  return (
    <AdminWallet
      pending={isPending}
      linked={linked}
      linking={link.isPending}
      onLink={() => link.mutate()}
    >
      <Outlet />
    </AdminWallet>
  );
}

export const Route = createFileRoute("/wallet")({
  component: WalletRouteLayout,
});
