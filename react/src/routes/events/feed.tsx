import { createFileRoute } from "@tanstack/react-router";
import { EventFeed } from "@eunomia/ui/events";
import { EventTopics } from "@/lib/eventTopics";
import { RecentActivity } from "@/components/RecentActivity";

export const Route = createFileRoute("/events/feed")({
  component: () => (
    <>
      <details className="mb-2 rounded-md border border-line px-3 py-2">
        <summary className="cursor-pointer font-medium">
          Recent activity by record · last 50 events
        </summary>
        <RecentActivity />
      </details>
      <EventFeed topics={EventTopics} />
    </>
  ),
});
