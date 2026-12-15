import { preparePage } from "@eunomia/ui";
import {
  getGetAllParticipantsQueryOptions,
  getGetMyselfQueryOptions,
} from "@/data/orval/participants/participants";
import { createFileRoute } from "@tanstack/react-router";
import Participants from "@/pages/Participants";

export const Route = createFileRoute("/participants/")({
  loader: ({ context: { queryClient } }) =>
    preparePage(
      Promise.all([
        queryClient.prefetchQuery(getGetAllParticipantsQueryOptions()),
        queryClient.prefetchQuery(getGetMyselfQueryOptions({ query: { retry: false } })),
      ]),
    ),
  component: Participants,
});
