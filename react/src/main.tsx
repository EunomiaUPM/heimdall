import React from "react";
import ReactDOM from "react-dom/client";
import { createRouter, RouterProvider } from "@tanstack/react-router";
import { MutationCache, QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { toast } from "sonner";
import { GeneralErrorComponent, setApiGatewayBase, ThemeContextProvider } from "@eunomia/ui";
import { routeTree } from "./routeTree.gen";
import "./index.css";

setApiGatewayBase(import.meta.env.VITE_API_PATH || "/api/v1");

// A failed action is toasted unless its mutation reports it itself.
export const queryClient = new QueryClient({
  mutationCache: new MutationCache({
    onError: (error, _variables, _context, mutation) => {
      if (!mutation.options.onError) toast.error(error.message);
    },
  }),
  defaultOptions: {
    queries: {
      staleTime: 15_000,
      refetchOnWindowFocus: false,
      retry: 1,
    },
  },
});

const router = createRouter({
  routeTree,
  context: { queryClient },
  basepath: "/admin",
  defaultPendingMs: Infinity,
  defaultPreload: "intent",
  defaultErrorComponent: GeneralErrorComponent,
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <ThemeContextProvider defaultTheme="dark">
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  </ThemeContextProvider>,
);
