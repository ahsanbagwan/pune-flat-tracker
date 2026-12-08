// Mirrors the Spring API records in api/src/main/java/org/flattracker/api/Dtos.java
export interface AreaPrice {
  area: string;
  askingPsf: number | null;
  registeredPsf: number | null;
  listingCount: number;
  transactionCount: number;
  includesDemoData: boolean;
}
export interface ProjectSummary {
  projectKey: string;
  reraNumber: string | null;
  name: string;
  developer: string;
  area: string;
  status: string;
  possessionDate: string | null;
  totalUnits: number;
  bookedUnits: number;
}
export interface Page<T> { items: T[]; page: number; size: number; total: number }
export interface InventoryLine { unitType: string; carpetAreaSqft: number; totalUnits: number; bookedUnits: number }
export interface BuildingDetail { name: string; inventory: InventoryLine[] }
export interface ProjectDetail {
  projectKey: string;
  reraNumber: string | null;
  name: string;
  developer: string;
  area: string;
  address: string | null;
  status: string;
  possessionDate: string | null;
  sourceUrl: string | null;
  buildings: BuildingDetail[];
}
export interface SaleRow {
  building: string; flatNumber: string; unitType: string; carpetAreaSqft: number;
  agreementValueInr: number; registeredOn: string; source: string; demo: boolean;
}
export interface ListingRow {
  building: string; flatNumber: string; unitType: string; carpetAreaSqft: number;
  askingPriceInr: number; capturedOn: string; source: string; demo: boolean;
}
export interface ProjectPrices { projectKey: string; transactions: SaleRow[]; listings: ListingRow[] }
