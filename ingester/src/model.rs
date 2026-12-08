use anyhow::{bail, Result};
use serde::Deserialize;

/// The normalized record the ingester loads. The MahaRERA page parser (to be written against
/// saved real pages) must produce exactly this shape; everything downstream only knows this.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRecord {
    pub rera_number: Option<String>,
    /// For old projects with no RERA number: must start with OLD-.
    pub legacy_code: Option<String>,
    pub name: String,
    pub developer: String,
    pub area: String,
    pub address: Option<String>,
    #[serde(default = "unknown")]
    pub status: String,
    pub possession_date: Option<String>, // YYYY-MM-DD
    pub source_url: Option<String>,
    #[serde(default)]
    pub buildings: Vec<BuildingRecord>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BuildingRecord {
    pub name: String,
    #[serde(default)]
    pub inventory: Vec<InventoryRecord>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InventoryRecord {
    pub unit_type: String,
    pub carpet_area_sqft: f64,
    pub total_units: i32,
    pub booked_units: i32,
}

fn unknown() -> String {
    "UNKNOWN".into()
}

const STATUSES: [&str; 4] = ["UNDER_CONSTRUCTION", "COMPLETED", "LAPSED", "UNKNOWN"];

impl ProjectRecord {
    /// Reject bad data before it reaches the database (the schema CHECKs are the second line).
    /// The unique key: the RERA number, or the legacy code for old projects.
    pub fn key(&self) -> &str {
        self.rera_number.as_deref().or(self.legacy_code.as_deref()).unwrap_or("")
    }

    pub fn validate(&self) -> Result<()> {
        match (&self.rera_number, &self.legacy_code) {
            (Some(r), _) => {
                if r.len() < 8 || !r.starts_with('P') || !r[1..].chars().all(|c| c.is_ascii_digit()) {
                    bail!("bad RERA number {r:?} (expected P followed by digits)");
                }
            }
            (None, Some(c)) => {
                if !c.starts_with("OLD-") || c.len() < 6 {
                    bail!("bad legacy code {c:?} (expected OLD- followed by an id)");
                }
            }
            (None, None) => bail!("a project needs a reraNumber or, for old projects, a legacyCode"),
        }
        let r = self.key();
        if self.name.trim().is_empty() || self.developer.trim().is_empty() || self.area.trim().is_empty() {
            bail!("{r}: name, developer and area are required");
        }
        if !STATUSES.contains(&self.status.as_str()) {
            bail!("{r}: unknown status {:?}", self.status);
        }
        if let Some(d) = &self.possession_date {
            chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")
                .map_err(|_| anyhow::anyhow!("{r}: possessionDate {d:?} is not YYYY-MM-DD"))?;
        }
        for b in &self.buildings {
            if b.name.trim().is_empty() {
                bail!("{r}: building with empty name");
            }
            for i in &b.inventory {
                if !(i.carpet_area_sqft > 0.0) || i.total_units < 0 || i.booked_units < 0 || i.booked_units > i.total_units {
                    bail!("{r}/{}: bad inventory row {:?}", b.name, i);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> ProjectRecord {
        serde_json::from_str(
            r#"{"reraNumber":"P52100000001","name":"Sample","developer":"D","area":"Baner",
                "buildings":[{"name":"A","inventory":[{"unitType":"2 BHK","carpetAreaSqft":640.5,"totalUnits":10,"bookedUnits":4}]}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn valid_record_passes() {
        ok().validate().unwrap();
    }

    #[test]
    fn old_project_needs_legacy_code() {
        let mut r = ok();
        r.rera_number = None;
        assert!(r.validate().is_err());
        r.legacy_code = Some("OLD-BANER-001".into());
        r.validate().unwrap();
        assert_eq!(r.key(), "OLD-BANER-001");
    }

    #[test]
    fn rejects_overbooked_inventory() {
        let mut r = ok();
        r.buildings[0].inventory[0].booked_units = 11;
        assert!(r.validate().is_err());
    }

    #[test]
    fn rejects_bad_rera_and_status_and_date() {
        let mut r = ok();
        r.rera_number = Some("X123".into());
        assert!(r.validate().is_err());
        let mut r = ok();
        r.status = "DONE".into();
        assert!(r.validate().is_err());
        let mut r = ok();
        r.possession_date = Some("31-12-2027".into());
        assert!(r.validate().is_err());
    }
}
