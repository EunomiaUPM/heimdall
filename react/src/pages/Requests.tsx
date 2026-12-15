import React from "react";
import { ProcessId } from "@eunomia/ui";
import { useNavigate } from "@tanstack/react-router";
import { ArrowRight } from "lucide-react";
import {
  Badge,
  Button,
  QueryTable,
  FormatDate,
  getFriendlyVCType,
  PageHeader,
  PageLayout,
  ParticipantLabel,
} from "@eunomia/ui";
import { useGetAllRequests } from "@/data/orval/approver/approver";
import type { RecvGrantDto } from "@/data/orval/model";

export default function Requests() {
  const navigate = useNavigate();

  const { data: requestsRes, isLoading, isFetching, isError, refetch } = useGetAllRequests();

  const requests: RecvGrantDto[] = requestsRes?.status === 200 ? requestsRes.data : [];

  return (
    <PageLayout>
      <PageHeader
        title="VC Requests"
        description="Verifiable credential requests submitted by peers to this authority."
      />

      <QueryTable<RecvGrantDto>
        pending={isLoading}
        failed={isError || requestsRes?.status !== 200}
        retry={refetch}
        className="text-sm"
        data={requestsRes?.status === 200 ? requests : undefined}
        loading={isFetching}
        keyExtractor={(r) => r.id}
        onRowClick={(r) =>
          void navigate({
            to: "/requests/$requestId",
            params: { requestId: r.id },
          })
        }
        emptyMessage="No credential requests found"
        emptyDescription="Incoming GNAP / OID4VCI requests from dataspace peers will appear here."
        searchPlaceholder="Search participant, type or ID"
        filters={[
          {
            id: "status",
            label: "Status",
            accessorKey: "status",
            options: [
              { label: "Pending", value: "Pending" },
              { label: "Processing", value: "Processing" },
              { label: "Approved", value: "Approved" },
              { label: "Finalized", value: "Finalized" },
            ],
          },
        ]}
        columns={[
          {
            header: "Participant",
            accessorKey: "participant_nick",
            cell: (r) =>
              r.participant_id ? (
                <ParticipantLabel id={r.participant_id} nick={r.participant_nick} />
              ) : (
                <span className="font-medium">{r.participant_nick || "Anonymous"}</span>
              ),
          },
          {
            header: "Request ID",
            accessorKey: "id",
            cell: (r) => (
              <ProcessId
                id={r.id}
                items={requests}
                open={() =>
                  void navigate({ to: "/requests/$requestId", params: { requestId: r.id } })
                }
              />
            ),
          },
          {
            header: "Credential Types",
            accessorKey: "vc_type_config",
            cell: (r) => {
              const types = r.vc_type_config ?? [];
              if (types.length === 0) {
                return <span className="text-muted-foreground">—</span>;
              }
              return (
                <div className="flex flex-wrap gap-1.5">
                  {types.map((t) => (
                    <Badge key={t} variant="info">
                      {getFriendlyVCType(t)}
                    </Badge>
                  ))}
                </div>
              );
            },
          },
          {
            header: "Role / Visibility",
            accessorKey: "role",
            cell: (r) => (
              <div className="flex items-center gap-1.5 whitespace-nowrap">
                <Badge variant="outline" className="font-mono text-xs">
                  {r.role}
                </Badge>
                <Badge variant="infoLighter">{r.visibility}</Badge>
              </div>
            ),
          },
          {
            header: "Status",
            accessorKey: "status",
            cell: (r) => (
              <Badge variant="status" state={r.status}>
                {r.status}
              </Badge>
            ),
          },
          {
            header: "Created",
            accessorKey: "created_at",
            sortKey: "created_at",
            sortValue: (r) => r.created_at,
            cell: (r) => (
              <span className="text-muted-foreground">
                <FormatDate date={r.created_at} />
              </span>
            ),
          },
          {
            header: "Actions",
            searchable: false,
            cell: (r) => (
              <Button
                variant="link"
                size="sm"
                onClick={(e) => {
                  e.stopPropagation();
                  void navigate({
                    to: "/requests/$requestId",
                    params: { requestId: r.id },
                  });
                }}
              >
                See request
                <ArrowRight className="ml-1 h-3.5 w-3.5" />
              </Button>
            ),
          },
        ]}
      />
    </PageLayout>
  );
}
