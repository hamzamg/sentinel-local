import { useEffect, useState } from "react";

import type { Page } from "./types";

const PAGE_NAMES: Page[] = [
  "overview",
  "processes",
  "network",
  "services",
  "startup",
  "tasks",
  "drivers",
  "timeline",
  "alerts",
  "investigations",
  "reports",
  "health",
  "settings",
  "about",
];

export interface Route {
  page: Page;
  id?: string;
}

export function parseHash(hash: string): Route {
  const raw = hash.replace(/^#\/?/, "");
  const [pagePart, id] = raw.split("/");
  if (pagePart && (PAGE_NAMES as string[]).includes(pagePart)) {
    return { page: pagePart as Page, id: id || undefined };
  }
  return { page: "overview" };
}

export function navigate(page: Page, id?: string) {
  window.location.hash = id ? `#/${page}/${encodeURIComponent(id)}` : `#/${page}`;
  window.scrollTo({ top: 0, behavior: "smooth" });
}

export function useRoute(): Route {
  const [route, setRoute] = useState<Route>(() => parseHash(window.location.hash));
  useEffect(() => {
    const onChange = () => setRoute(parseHash(window.location.hash));
    window.addEventListener("hashchange", onChange);
    return () => window.removeEventListener("hashchange", onChange);
  }, []);
  return route;
}
