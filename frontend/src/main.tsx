import { createRoot } from "react-dom/client";
import "@fontsource-variable/plus-jakarta-sans";
import "./style.css";
import "./dashboard.css";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import App from "./App";
const client = new QueryClient({
  defaultOptions: {
    queries: { gcTime: 0, retry: false, refetchOnWindowFocus: false },
  },
});
createRoot(document.getElementById("root")!).render(
  <QueryClientProvider client={client}>
    <App />
  </QueryClientProvider>,
);
