package org.flattracker.api;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.List;

public final class Dtos {
    private Dtos() { }

    public record AreaSummary(String name, long projectCount) { }

    public record ProjectSummary(String projectKey, String reraNumber, String name, String developer, String area, String status,
                                 LocalDate possessionDate, long totalUnits, long bookedUnits) { }

    public record Page<T>(List<T> items, int page, int size, long total) { }

    public record InventoryLine(String unitType, BigDecimal carpetAreaSqft, int totalUnits, int bookedUnits) { }

    public record BuildingDetail(String name, List<InventoryLine> inventory) { }

    public record ProjectDetail(String projectKey, String reraNumber, String name, String developer, String area, String address,
                                String status, LocalDate possessionDate, String sourceUrl,
                                List<BuildingDetail> buildings) { }

    public record SaleRow(String building, String flatNumber, String unitType, BigDecimal carpetAreaSqft,
                          long agreementValueInr, LocalDate registeredOn, String source, boolean demo) { }

    public record ListingRow(String building, String flatNumber, String unitType, BigDecimal carpetAreaSqft,
                             long askingPriceInr, LocalDate capturedOn, String source, boolean demo) { }

    public record ProjectPrices(String projectKey, List<SaleRow> transactions, List<ListingRow> listings) { }

    /** Average price per sq ft of carpet area; null when there are no rows of that kind. */
    public record AreaPrice(String area, Long askingPsf, Long registeredPsf, long listingCount,
                            long transactionCount, boolean includesDemoData) { }
}
