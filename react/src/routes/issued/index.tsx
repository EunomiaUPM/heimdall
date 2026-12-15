import { preparePage } from "@eunomia/ui";
import { getGetAllIssuedQueryOptions } from "@/data/orval/issued/issued";
import { createFileRoute } from "@tanstack/react-router";
import Issued from "@/pages/Issued";

export const Route = createFileRoute("/issued/")({
  loader: ({ context: { queryClient } }) =>
    preparePage(queryClient.prefetchQuery(getGetAllIssuedQueryOptions())),
  component: Issued,
});
