import { describe, expect, it } from "vitest";
import { formatInr, formatPsf, summarisePrices } from "./format";

describe("formatInr", () => {
  it("uses crore and lakh", () => {
    expect(formatInr(12_340_000)).toBe("₹1.23 Cr");
    expect(formatInr(9_240_000)).toBe("₹92.4 L");
    expect(formatInr(null)).toBe("–");
  });
});

describe("formatPsf", () => {
  it("groups digits the Indian way", () => {
    expect(formatPsf(1234567)).toBe("₹12,34,567/sq ft");
  });
});

describe("summarisePrices", () => {
  const sale = { building: "A", flatNumber: "A-101", unitType: "2 BHK", carpetAreaSqft: 100, agreementValueInr: 1_000_000, registeredOn: "2026-01-01", source: "s", demo: true };
  const listing = { building: "A", flatNumber: "A-102", unitType: "2 BHK", carpetAreaSqft: 100, askingPriceInr: 1_100_000, capturedOn: "2026-01-01", source: "s", demo: true };
  it("computes the asking premium over registered price", () => {
    const s = summarisePrices([sale], [listing]);
    expect(s.askingPsf).toBe(11000);
    expect(s.registeredPsf).toBe(10000);
    expect(s.premiumPct).toBeCloseTo(10);
  });
  it("has no premium when one side is missing", () => {
    expect(summarisePrices([sale], []).premiumPct).toBeNull();
    expect(summarisePrices([], []).askingPsf).toBeNull();
  });
});
