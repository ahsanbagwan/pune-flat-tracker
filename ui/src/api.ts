import type { AreaPrice, Page, ProjectDetail, ProjectPrices, ProjectSummary } from "./types";

const BASE: string = import.meta.env.VITE_API_URL ?? "http://localhost:8080";

async function get<T>(path: string): Promise<T> {
  const res = await fetch(`${BASE}${path}`);
  if (!res.ok) throw new Error(`${res.status} ${res.statusText} for ${path}`);
  return (await res.json()) as T;
}

export const api = {
  areaPrices: () => get<AreaPrice[]>("/api/areas/prices"),
  projects: (area: string, status = "") =>
    get<Page<ProjectSummary>>(
      `/api/projects?area=${encodeURIComponent(area)}${status ? `&status=${encodeURIComponent(status)}` : ""}&size=100`,
    ),
  project: (key: string) => get<ProjectDetail>(`/api/projects/${encodeURIComponent(key)}`),
  prices: (key: string) => get<ProjectPrices>(`/api/projects/${encodeURIComponent(key)}/prices`),
};
