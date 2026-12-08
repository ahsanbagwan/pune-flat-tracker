import type { ListingRow, SaleRow } from "./types";

/** 12,340,000 -> "₹1.23 Cr", 9,240,000 -> "₹92.4 L" (Indian units). */
export function formatInr(v: number | null | undefined): string {
  if (v == null) return "–";
  if (v >= 1e7) return `₹${(v / 1e7).toFixed(2)} Cr`;
  if (v >= 1e5) return `₹${(v / 1e5).toFixed(1)} L`;
  return `₹${new Intl.NumberFormat("en-IN").format(Math.round(v))}`;
}

export function formatPsf(v: number | null | undefined): string {
  return v == null ? "–" : `₹${new Intl.NumberFormat("en-IN").format(Math.round(v))}/sq ft`;
}

export const STATUS_LABEL: Record<string, string> = {
  UNDER_CONSTRUCTION: "Under construction",
  COMPLETED: "Completed",
  LAPSED: "Lapsed",
  UNKNOWN: "Unknown",
};

function avg(xs: number[]): number | null {
  return xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null;
}

export interface PriceSummary {
  askingPsf: number | null;
  registeredPsf: number | null;
  /** asking minus registered, as a percentage of registered; null when either side is missing */
  premiumPct: number | null;
}

export function summarisePrices(sales: SaleRow[], listings: ListingRow[]): PriceSummary {
  const askingPsf = avg(listings.map((l) => l.askingPriceInr / l.carpetAreaSqft));
  const registeredPsf = avg(sales.map((s) => s.agreementValueInr / s.carpetAreaSqft));
  const premiumPct = askingPsf != null && registeredPsf ? ((askingPsf - registeredPsf) / registeredPsf) * 100 : null;
  return { askingPsf, registeredPsf, premiumPct };
}
