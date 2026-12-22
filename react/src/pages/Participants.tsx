import React from "react";
import { Link, useNavigate } from "@tanstack/react-router";
import { Library, Network, ShieldCheck } from "lucide-react";
import {
  Badge,
  type BadgeRole,
  CountBadge,
  FieldGrid,
  FormatDate,
  Identifier,
  PageHeader,
  PageLayout,
} from "@eunomia/ui";
import { useGetAllParticipants, useGetMyself } from "@/data/orval/participants/participants";
import type { ParticipantDto } from "@/data/orval/model";
import { QueryTable } from "@eunomia/ui";

// This authority, read from /mates/myself, and the participants it has stored.
export default function Participants() {
  const navigate = useNavigate();
  const {
    data: participantsRes,
    isPending,
    isFetching,
    isError,
    refetch,
  } = useGetAllParticipants();
  const { data: myselfRes } = useGetMyself({ query: { retry: false } });

  const myAgent = myselfRes?.status === 200 ? myselfRes.data : undefined;
  const participants = participantsRes?.status === 200 ? participantsRes.data : undefined;

  return (
    <PageLayout>
      <PageHeader
        title="Participants"
        badge={participants ? <CountBadge n={participants.length} showZero /> : null}
      />

      {myAgent && (
        <section aria-label="This authority" className="agent-summary">
          <FieldGrid
            columns={4}
            fields={[
              {
                label: "This authority",
                value: (
                  <Link
                    to="/participants/$participantId"
                    params={{ participantId: myAgent.participant_id }}
                    className="font-medium hover:underline"
                  >
                    {myAgent.participant_nick || "Unnamed authority"}
                  </Link>
                ),
              },
              {
                label: "Role",
                value: (
                  <Badge variant="role" dsrole={myAgent.participant_type as BadgeRole}>
                    {myAgent.participant_type}
                  </Badge>
                ),
              },
              {
                label: "DID",
                value: <Identifier value={myAgent.participant_id} tail={12} />,
              },
              {
                label: "Base URL",
                value: (
                  <span
                    title={myAgent.base_url ?? undefined}
                    className="block truncate font-mono text-xs"
                  >
                    {myAgent.base_url}
                  </span>
                ),
              },
            ]}
          />
        </section>
      )}

      <QueryTable<ParticipantDto>
        className="participant-list"
        pending={isPending}
        failed={isError || (!isPending && participantsRes?.status !== 200)}
        retry={() => void refetch()}
        data={participants}
        loading={isFetching}
        keyExtractor={(p) => p.participant_id}
        onRowClick={(p) =>
          void navigate({
            to: "/participants/$participantId",
            params: { participantId: p.participant_id },
          })
        }
        emptyMessage="No participants registered yet"
        searchPlaceholder="Search name, DID or URL"
        filters={[
          {
            id: "type",
            label: "Type",
            accessorKey: "participant_type",
            options: [
              { label: "Agent", value: "Agent" },
              { label: "Authority", value: "Authority" },
              { label: "Catalog", value: "Catalog" },
            ],
          },
        ]}
        columns={[
          {
            header: "Participant",
            accessorKey: "participant_nick",
            cell: (p) => (
              <Link
                to="/participants/$participantId"
                params={{ participantId: p.participant_id }}
                onClick={(e: React.MouseEvent) => e.stopPropagation()}
                className="inline-flex items-center gap-2 font-medium hover:underline"
              >
                {p.participant_type === "Authority" ? (
                  <ShieldCheck aria-hidden size={15} />
                ) : p.participant_type === "Catalog" ? (
                  <Library aria-hidden size={15} />
                ) : (
                  <Network aria-hidden size={15} />
                )}
                {p.participant_nick || "Unknown"}
              </Link>
            ),
          },
          {
            header: "Type",
            accessorKey: "participant_type",
            className: "w-32",
            cell: (p) => (
              <Badge variant="role" dsrole={p.participant_type as BadgeRole} size="sm">
                {p.participant_type}
              </Badge>
            ),
          },
          {
            header: "DID",
            accessorKey: "participant_id",
            cell: (p) => <Identifier value={p.participant_id} tail={12} />,
          },
          {
            header: "Added on",
            accessorKey: "saved_at",
            sortKey: "created_at",
            sortValue: (p) => p.saved_at,
            className: "w-44 whitespace-nowrap",
            cell: (p) => <FormatDate date={p.saved_at} />,
          },
        ]}
      />
    </PageLayout>
  );
}
