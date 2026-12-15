import { ActivityList, QueryPanel } from "@eunomia/ui";
import { useListEventsFeed } from "@/data/orval/events/events";
import { EventTopics } from "@/lib/eventTopics";

/** A bounded, read-only summary. The full feed remains the source of individual payloads. */
export function RecentActivity({ compact = false }: { compact?: boolean }) {
  const { data, isPending, refetch, isFetching, isError } = useListEventsFeed({
    limit: 50,
    sort: "created_at_desc",
  });
  const events =
    data?.status === 200
      ? data.data.items.map((event) => ({
          ...event,
          correlation: { correlation_id: event.correlation_id },
        }))
      : [];
  return (
    <QueryPanel pending={isPending} failed={data?.status !== 200} retry={() => void refetch()}>
      <ActivityList
        events={events}
        compact={compact}
        resolve={EventTopics.link}
        describe={(topic) => EventTopics.describe(topic)}
        isError={isError}
        isFetching={isFetching}
        refetch={refetch}
      />
    </QueryPanel>
  );
}
