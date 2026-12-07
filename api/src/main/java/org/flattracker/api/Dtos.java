package org.flattracker.api;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.List;

public final class Dtos {
    private Dtos() { }

    public record AreaSummary(String name, long projectCount) { }

    public record ProjectSummary(String reraNumber, String name, String developer, String area, String status,
                                 LocalDate possessionDate, long totalUnits, long bookedUnits) { }

    public record Page<T>(List<T> items, int page, int size, long total) { }

    public record InventoryLine(String unitType, BigDecimal carpetAreaSqft, int totalUnits, int bookedUnits) { }

    public record BuildingDetail(String name, List<InventoryLine> inventory) { }

    public record ProjectDetail(String reraNumber, String name, String developer, String area, String address,
                                String status, LocalDate possessionDate, String sourceUrl,
                                List<BuildingDetail> buildings) { }
}
