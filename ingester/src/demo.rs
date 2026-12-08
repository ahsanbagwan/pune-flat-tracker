//! Deterministic DEMO price generator. Every row it writes has is_demo = true and a source of
//! DEMO-GENERATOR, so generated figures can never be mistaken for real ones. Same seed, same data.
//!
//! For each building's inventory row it creates up to MAX_SALES registered transactions (for the
//! booked flats) and up to MAX_LISTINGS asking prices (for the unbooked flats), with prices from a
//! rough price-per-sq-ft by area. The base rates are ASSUMPTIONS for demo realism, not market data.
use anyhow::Result;
use chrono::{Duration, NaiveDate};
use tokio_postgres::Client;

pub const SOURCE: &str = "DEMO-GENERATOR";
const MAX_SALES: i32 = 12;
const MAX_LISTINGS: i32 = 8;

/// Assumed price per sq ft of CARPET area in INR (demo only).
pub fn base_psf(area: &str) -> f64 {
    match area.to_ascii_lowercase().as_str() {
        "baner" => 14500.0,
        "kharadi" => 13000.0,
        "wakad" => 11500.0,
        "hinjewadi" => 10500.0,
        "kothrud" => 15500.0,
        _ => 11000.0,
    }
}

/// splitmix64: tiny deterministic PRNG, no dependency.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// uniform in [lo, hi)
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (self.next() >> 11) as f64 / (1u64 << 53) as f64 * (hi - lo)
    }
}

/// Round to the nearest 10,000 rupees, like real agreement values tend to be.
pub fn round_price(v: f64) -> i64 {
    ((v / 10_000.0).round() as i64) * 10_000
}

pub fn flat_number(building: &str, index: i32) -> String {
    let floor = index / 4 + 1;
    let unit = index % 4 + 1;
    let tag: String = building.chars().filter(|c| c.is_alphanumeric()).collect();
    format!("{tag}-{floor}{unit:02}")
}

pub async fn run(db: &mut Client, seed: u64, today: NaiveDate) -> Result<(u64, u64)> {
    let rows = db
        .query(
            "SELECT b.id, b.name AS building, a.name AS area, p.status, i.unit_type,
                    i.carpet_area_sqft::float8 AS carpet, i.total_units, i.booked_units
             FROM inventory i JOIN building b ON b.id = i.building_id JOIN project p ON p.id = b.project_id
             JOIN area a ON a.id = p.area_id ORDER BY b.id, i.unit_type, i.carpet_area_sqft",
            &[],
        )
        .await?;

    let tx = db.transaction().await?;
    tx.execute("DELETE FROM sale_transaction WHERE is_demo", &[]).await?;
    tx.execute("DELETE FROM listing WHERE is_demo", &[]).await?;

    let mut rng = Rng(seed);
    let (mut sales, mut listings) = (0u64, 0u64);
    let mut next_index: std::collections::HashMap<i64, i32> = Default::default();
    for r in rows {
        let bid: i64 = r.get("id");
        let building: String = r.get("building");
        let area: String = r.get("area");
        let status: String = r.get("status");
        let unit_type: String = r.get("unit_type");
        let carpet: f64 = r.get("carpet");
        let total: i32 = r.get("total_units");
        let booked: i32 = r.get("booked_units");
        // Finished (older) projects are assumed cheaper per sq ft than new launches.
        let age = if status == "COMPLETED" { 0.90 } else { 1.0 };
        let psf = base_psf(&area) * age;

        for _ in 0..booked.min(MAX_SALES) {
            let idx = next_index.entry(bid).or_insert(0);
            let flat = flat_number(&building, *idx);
            *idx += 1;
            let price = round_price(carpet * psf * rng.range(0.90, 1.10));
            let date = today - Duration::days(rng.range(30.0, 730.0) as i64);
            sales += tx
                .execute(
                    "INSERT INTO sale_transaction(building_id,flat_number,unit_type,carpet_area_sqft,agreement_value_inr,registered_on,source,is_demo)
                     VALUES ($1,$2,$3,$4::float8::numeric,$5,$6::text::date,$7,true) ON CONFLICT DO NOTHING",
                    &[&bid, &flat, &unit_type, &carpet, &price, &date.to_string(), &SOURCE],
                )
                .await?;
        }
        for _ in 0..(total - booked).clamp(0, MAX_LISTINGS) {
            let idx = next_index.entry(bid).or_insert(0);
            let flat = flat_number(&building, *idx);
            *idx += 1;
            let price = round_price(carpet * psf * rng.range(1.00, 1.15));
            let date = today - Duration::days(rng.range(0.0, 30.0) as i64);
            listings += tx
                .execute(
                    "INSERT INTO listing(building_id,flat_number,unit_type,carpet_area_sqft,asking_price_inr,captured_on,source,is_demo)
                     VALUES ($1,$2,$3,$4::float8::numeric,$5,$6::text::date,$7,true) ON CONFLICT DO NOTHING",
                    &[&bid, &flat, &unit_type, &carpet, &price, &date.to_string(), &SOURCE],
                )
                .await?;
        }
    }
    tx.commit().await?;
    Ok((sales, listings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_and_in_range() {
        let (mut a, mut b) = (Rng(42), Rng(42));
        for _ in 0..100 {
            let x = a.range(0.9, 1.1);
            assert_eq!(x, b.range(0.9, 1.1));
            assert!((0.9..1.1).contains(&x));
        }
    }

    #[test]
    fn prices_round_to_ten_thousand_and_flats_are_unique() {
        assert_eq!(round_price(8_123_456.0), 8_120_000);
        let flats: std::collections::HashSet<_> = (0..40).map(|i| flat_number("Wing A", i)).collect();
        assert_eq!(flats.len(), 40);
        assert_eq!(flat_number("Wing A", 0), "WingA-101");
    }
}
