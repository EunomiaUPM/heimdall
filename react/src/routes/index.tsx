import { createFileRoute } from "@tanstack/react-router";
import Home from "@/pages/Home";

// export const Route = createFileRoute("/")({
//   beforeLoad: () => {
//     throw redirect({ to: "/home" });
//   },
// });
/** The same page as `/home`. */
export const Route = createFileRoute("/")({
  component: Home,
});
