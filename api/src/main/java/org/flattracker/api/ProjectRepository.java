package org.flattracker.api;

import org.flattracker.api.Dtos.*;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Repository;

import java.sql.Date;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;

@Repository
public class ProjectRepository {
    private final JdbcTemplate jdbc;

    public ProjectRepository(JdbcTemplate jdbc) {
        this.jdbc = jdbc;
    }

    public List<AreaSummary> areas() {
        return jdbc.query(
                "SELECT a.name, count(p.id) AS n FROM area a LEFT JOIN project p ON p.area_id = a.id GROUP BY a.name ORDER BY a.name",
                (rs, i) -> new AreaSummary(rs.getString("name"), rs.getLong("n")));
    }

    /** Filters are optional; values are always bound parameters, never concatenated. */
    public Page<ProjectSummary> search(String area, String developer, String status, int page, int size) {
        StringBuilder where = new StringBuilder(" WHERE 1=1");
        List<Object> args = new ArrayList<>();
        if (area != null && !area.isBlank()) { where.append(" AND lower(a.name) = lower(?)"); args.add(area); }
        if (developer != null && !developer.isBlank()) { where.append(" AND d.name ILIKE ?"); args.add("%" + developer + "%"); }
        if (status != null && !status.isBlank()) { where.append(" AND p.status = ?"); args.add(status); }

        String from = " FROM project p JOIN area a ON a.id = p.area_id JOIN developer d ON d.id = p.developer_id";
        Long total = jdbc.queryForObject("SELECT count(*)" + from + where, Long.class, args.toArray());

        List<Object> pageArgs = new ArrayList<>(args);
        pageArgs.add(size);
        pageArgs.add((long) page * size);
        List<ProjectSummary> items = jdbc.query(
                "SELECT p.project_key, p.rera_number, p.name, d.name AS developer, a.name AS area, p.status, p.possession_date,"
                        + " COALESCE((SELECT sum(i.total_units) FROM building b JOIN inventory i ON i.building_id = b.id WHERE b.project_id = p.id), 0) AS total_units,"
                        + " COALESCE((SELECT sum(i.booked_units) FROM building b JOIN inventory i ON i.building_id = b.id WHERE b.project_id = p.id), 0) AS booked_units"
                        + from + where + " ORDER BY a.name, p.name LIMIT ? OFFSET ?",
                (rs, i) -> {
                    Date d2 = rs.getDate("possession_date");
                    return new ProjectSummary(rs.getString("project_key"), rs.getString("rera_number"), rs.getString("name"), rs.getString("developer"),
                            rs.getString("area"), rs.getString("status"), d2 == null ? null : d2.toLocalDate(),
                            rs.getLong("total_units"), rs.getLong("booked_units"));
                },
                pageArgs.toArray());
        return new Page<>(items, page, size, total == null ? 0 : total);
    }

    public Optional<ProjectDetail> detail(String projectKey) {
        List<Map<String, Object>> head = jdbc.queryForList(
                "SELECT p.id, p.project_key, p.rera_number, p.name, d.name AS developer, a.name AS area, p.address, p.status,"
                        + " p.possession_date, p.source_url FROM project p JOIN area a ON a.id = p.area_id"
                        + " JOIN developer d ON d.id = p.developer_id WHERE p.project_key = ?", projectKey);
        if (head.isEmpty()) {
            return Optional.empty();
        }
        Map<String, Object> h = head.get(0);
        long projectId = ((Number) h.get("id")).longValue();

        Map<String, List<InventoryLine>> byBuilding = new LinkedHashMap<>();
        jdbc.query("SELECT b.name AS building, i.unit_type, i.carpet_area_sqft, i.total_units, i.booked_units"
                        + " FROM building b LEFT JOIN inventory i ON i.building_id = b.id"
                        + " WHERE b.project_id = ? ORDER BY b.name, i.unit_type, i.carpet_area_sqft",
                rs -> {
                    List<InventoryLine> lines = byBuilding.computeIfAbsent(rs.getString("building"), k -> new ArrayList<>());
                    if (rs.getString("unit_type") != null) {
                        lines.add(new InventoryLine(rs.getString("unit_type"), rs.getBigDecimal("carpet_area_sqft"),
                                rs.getInt("total_units"), rs.getInt("booked_units")));
                    }
                }, projectId);
        List<BuildingDetail> buildings = byBuilding.entrySet().stream()
                .map(e -> new BuildingDetail(e.getKey(), e.getValue())).toList();

        Date pd = (Date) h.get("possession_date");
        return Optional.of(new ProjectDetail((String) h.get("project_key"), (String) h.get("rera_number"), (String) h.get("name"),
                (String) h.get("developer"), (String) h.get("area"), (String) h.get("address"),
                (String) h.get("status"), pd == null ? null : pd.toLocalDate(), (String) h.get("source_url"), buildings));
    }

    public ProjectPrices prices(String projectKey) {
        List<SaleRow> sales = jdbc.query(
                "SELECT b.name AS building, s.flat_number, s.unit_type, s.carpet_area_sqft, s.agreement_value_inr,"
                        + " s.registered_on, s.source, s.is_demo FROM sale_transaction s"
                        + " JOIN building b ON b.id = s.building_id JOIN project p ON p.id = b.project_id"
                        + " WHERE p.project_key = ? ORDER BY s.registered_on DESC, s.flat_number",
                (rs, i) -> new SaleRow(rs.getString("building"), rs.getString("flat_number"), rs.getString("unit_type"),
                        rs.getBigDecimal("carpet_area_sqft"), rs.getLong("agreement_value_inr"),
                        rs.getDate("registered_on").toLocalDate(), rs.getString("source"), rs.getBoolean("is_demo")),
                projectKey);
        List<ListingRow> listings = jdbc.query(
                "SELECT b.name AS building, l.flat_number, l.unit_type, l.carpet_area_sqft, l.asking_price_inr,"
                        + " l.captured_on, l.source, l.is_demo FROM listing l"
                        + " JOIN building b ON b.id = l.building_id JOIN project p ON p.id = b.project_id"
                        + " WHERE p.project_key = ? ORDER BY l.captured_on DESC, l.flat_number",
                (rs, i) -> new ListingRow(rs.getString("building"), rs.getString("flat_number"), rs.getString("unit_type"),
                        rs.getBigDecimal("carpet_area_sqft"), rs.getLong("asking_price_inr"),
                        rs.getDate("captured_on").toLocalDate(), rs.getString("source"), rs.getBoolean("is_demo")),
                projectKey);
        return new ProjectPrices(projectKey, sales, listings);
    }

    public List<AreaPrice> areaPrices() {
        return jdbc.query(
                "SELECT a.name,"
                        + " (SELECT round(avg(l.asking_price_inr / l.carpet_area_sqft)) FROM listing l JOIN building b ON b.id = l.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id) AS asking_psf,"
                        + " (SELECT round(avg(s.agreement_value_inr / s.carpet_area_sqft)) FROM sale_transaction s JOIN building b ON b.id = s.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id) AS registered_psf,"
                        + " (SELECT count(*) FROM listing l JOIN building b ON b.id = l.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id) AS listing_count,"
                        + " (SELECT count(*) FROM sale_transaction s JOIN building b ON b.id = s.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id) AS transaction_count,"
                        + " (EXISTS (SELECT 1 FROM listing l JOIN building b ON b.id = l.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id AND l.is_demo)"
                        + "  OR EXISTS (SELECT 1 FROM sale_transaction s JOIN building b ON b.id = s.building_id JOIN project p ON p.id = b.project_id WHERE p.area_id = a.id AND s.is_demo)) AS has_demo"
                        + " FROM area a ORDER BY a.name",
                (rs, i) -> new AreaPrice(rs.getString("name"),
                        rs.getObject("asking_psf") == null ? null : rs.getLong("asking_psf"),
                        rs.getObject("registered_psf") == null ? null : rs.getLong("registered_psf"),
                        rs.getLong("listing_count"), rs.getLong("transaction_count"), rs.getBoolean("has_demo")));
    }
}
