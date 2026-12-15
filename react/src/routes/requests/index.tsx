import { preparePage } from "@eunomia/ui";
import { getGetAllRequestsQueryOptions } from "@/data/orval/approver/approver";
import { createFileRoute } from "@tanstack/react-router";
import Requests from "@/pages/Requests";

export const Route = createFileRoute("/requests/")({
  loader: ({ context: { queryClient } }) =>
    preparePage(queryClient.prefetchQuery(getGetAllRequestsQueryOptions())),
  component: Requests,
});
