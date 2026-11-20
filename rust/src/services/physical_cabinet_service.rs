//! Filtered, cursor-paginated reads from the existing physical asset registry.
use crate::{
    domain::physical_asset::{self, CabinetTechnology},
    services::physical_asset_service::default_cabinet_technology,
};
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(test)]
use sqlx::Transaction;
use sqlx::{Executor, PgPool, Postgres};

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct CabinetFilters {
    /// Exact operational number (the cabinet's existing operational_code), e.g. 10.
    pub cabinet_number: Option<String>,
    /// Explicit technology; absent legacy values are DA_VERIFICARE.
    pub technology: Option<CabinetTechnology>,
    /// Case-insensitive exact match of the cabinet's own central_area.
    pub central_area: Option<String>,
    /// Case-insensitive literal substring of the cabinet's own address.
    pub address: Option<String>,
    /// Exclusive asset_id cursor from the preceding page.
    pub after: Option<String>,
}

impl CabinetFilters {
    pub fn validate(&self) -> Result<(), &'static str> {
        if let Some(after) = &self.after {
            physical_asset::identifier(after)?;
        }
        for filter in [&self.cabinet_number, &self.central_area, &self.address]
            .into_iter()
            .flatten()
        {
            if filter.trim().is_empty()
                || filter.len() > 256
                || filter.chars().any(char::is_control)
            {
                return Err("invalid cabinet filter");
            }
        }
        Ok(())
    }

    fn matches(&self, row: &Value) -> bool {
        let asset = &row["asset"];
        let details = &asset["asset"]["details"];
        if let Some(number) = &self.cabinet_number {
            let Some(actual) = asset["operational_code"].as_str() else {
                return false;
            };
            if actual.trim() != number.trim() {
                return false;
            }
        }
        if let Some(filter) = self.technology {
            let Some(actual) = details["technology"].as_str() else {
                return false;
            };
            let actual = if actual.eq_ignore_ascii_case("FIBRA") {
                "FTTH"
            } else {
                actual
            };
            if !actual.eq_ignore_ascii_case(filter.as_str()) {
                return false;
            }
        }
        if let Some(central) = &self.central_area {
            let Some(actual) = details["central_area"].as_str() else {
                return false;
            };
            if actual.to_lowercase() != central.trim().to_lowercase() {
                return false;
            }
        }
        if let Some(search) = &self.address {
            let address = &asset["address"];
            let fields = [
                "street_name",
                "street_number",
                "postal_code",
                "city",
                "province",
            ];
            let actual = fields
                .iter()
                .filter_map(|field| address[*field].as_str())
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            if !actual.contains(&search.trim().to_lowercase()) {
                return false;
            }
        }
        true
    }
}

#[derive(Serialize)]
pub struct CabinetPage {
    pub items: Vec<Value>,
    pub next_after: Option<String>,
}

// Bounded keyset scan. Filtering is performed by the same pure Rust predicate
// exercised offline. The cursor advances over scanned, not only matched, rows.
const LIST_CABINETS_SQL: &str = r#"
SELECT jsonb_build_object('asset_id',asset_id,'asset',attributes,'revision',revision,
    'metadata_status',metadata_status,'legacy_source_table',legacy_source_table,
    'legacy_source_id',legacy_source_id)
FROM physical_asset_records
WHERE asset_kind='CABINET'
  AND ($1::text IS NULL OR asset_id>$1)
ORDER BY asset_id LIMIT 1001
"#;

pub async fn list(pool: &PgPool, filters: &CabinetFilters) -> Result<CabinetPage, &'static str> {
    list_with_executor(pool, filters).await
}

async fn list_with_executor<'e, E>(
    executor: E,
    filters: &CabinetFilters,
) -> Result<CabinetPage, &'static str>
where
    E: Executor<'e, Database = Postgres>,
{
    filters.validate()?;
    let rows: Vec<Value> = sqlx::query_scalar(LIST_CABINETS_SQL)
        .bind(filters.after.as_deref())
        .fetch_all(executor)
        .await
        .map_err(|_| "physical cabinet inventory failed")?;
    page(rows, filters)
}

#[cfg(test)]
pub(crate) async fn list_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    filters: &CabinetFilters,
) -> Result<CabinetPage, &'static str> {
    list_with_executor(&mut **transaction, filters).await
}

fn page(rows: Vec<Value>, filters: &CabinetFilters) -> Result<CabinetPage, &'static str> {
    let total = rows.len();
    let mut items = Vec::new();
    let mut last_scanned = None;
    let mut scanned = 0;
    for mut row in rows.into_iter().take(1000) {
        last_scanned = Some(
            row["asset_id"]
                .as_str()
                .ok_or("physical cabinet cursor unavailable")?
                .to_owned(),
        );
        scanned += 1;
        default_cabinet_technology(&mut row);
        if filters.matches(&row) {
            items.push(row);
        }
        if items.len() == 100 {
            break;
        }
    }
    Ok(CabinetPage {
        items,
        next_after: if scanned < total { last_scanned } else { None },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(id: &str, tech: Option<&str>, street: &str) -> Value {
        cabinet_row(id, id, tech, "CENTRALE TEST", street)
    }

    fn cabinet_row(
        id: &str,
        operational_number: &str,
        tech: Option<&str>,
        central_area: &str,
        street: &str,
    ) -> Value {
        let mut details = json!({"cabinet_type":"ARLO","central_area":central_area});
        if let Some(tech) = tech {
            details["technology"] = json!(tech);
        }
        json!({"asset_id":id,"asset":{"asset_id":id,"operational_code":operational_number,
            "address":{"street_name":street,"street_number":"1","city":"Test"},
            "geolocation":null,"asset":{"kind":"CABINET","details":details}},"revision":1})
    }

    #[test]
    fn unknown_legacy_and_pagination_are_conservative() {
        let mut rows = vec![row("A", None, "Via Uno")];
        rows.extend((1..=100).map(|i| row(&format!("B{i:03}"), Some("FTTH"), "Via Due")));
        let result = page(rows, &CabinetFilters::default()).unwrap();
        assert_eq!(result.items.len(), 100);
        assert_eq!(
            result.items[0]["asset"]["asset"]["details"]["technology"],
            "DA_VERIFICARE"
        );
        assert_eq!(result.items[0]["asset"]["geolocation"], Value::Null);
        assert_eq!(result.next_after.as_deref(), Some("B099"));
    }

    #[test]
    fn legacy_missing_technology_is_searchable_as_unknown() {
        let filters = CabinetFilters {
            cabinet_number: Some("10".into()),
            technology: Some(CabinetTechnology::DaVerificare),
            central_area: Some("CENTRALE TEST".into()),
            ..Default::default()
        };
        let result = page(
            vec![cabinet_row(
                "LEGACY-10",
                "10",
                None,
                "CENTRALE TEST",
                "Via Uno",
            )],
            &filters,
        )
        .unwrap();

        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0]["asset"]["asset_id"], "LEGACY-10");
        assert_eq!(
            result.items[0]["asset"]["asset"]["details"]["technology"],
            "DA_VERIFICARE"
        );
    }

    #[test]
    fn filters_reject_invalid_values() {
        assert!(
            CabinetFilters {
                cabinet_number: Some(" ".into()),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            CabinetFilters {
                address: Some(" ".into()),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            CabinetFilters {
                after: Some("../x".into()),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            CabinetFilters {
                technology: Some(CabinetTechnology::Fttc),
                cabinet_number: None,
                central_area: Some("CENTRALE TEST".into()),
                address: Some("Via Due".into()),
                after: None
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn distinct_cabinets_filters_and_unknown_gps() {
        let rows = vec![
            row("CAB-1", Some("IBRIDO"), "Via Uno"),
            row("CAB-2", Some("RAME"), "Via Due"),
            row("CAB-3", Some("FTTH"), "Via Tre"),
            row("CAB-4", Some("FTTC"), "Via Quattro"),
            row("CAB-5", None, "Via Cinque"),
        ];
        let all = page(rows.clone(), &CabinetFilters::default()).unwrap();
        assert_eq!(all.items.len(), 5);
        let ids: std::collections::HashSet<_> = all
            .items
            .iter()
            .map(|r| r["asset"]["asset_id"].as_str().unwrap())
            .collect();
        assert_eq!(ids.len(), 5);
        for item in &all.items {
            assert_eq!(
                item["asset"]["asset"]["details"]["central_area"],
                "CENTRALE TEST"
            );
            assert_eq!(item["asset"]["geolocation"], Value::Null);
        }
        assert_ne!(
            all.items[0]["asset"]["address"],
            all.items[1]["asset"]["address"]
        );
        for (tech, expected) in [
            (CabinetTechnology::Ibrido, "CAB-1"),
            (CabinetTechnology::Rame, "CAB-2"),
            (CabinetTechnology::Ftth, "CAB-3"),
            (CabinetTechnology::Fttc, "CAB-4"),
            (CabinetTechnology::DaVerificare, "CAB-5"),
        ] {
            let filter = CabinetFilters {
                technology: Some(tech),
                central_area: Some("centrale test".into()),
                ..Default::default()
            };
            let result = page(rows.clone(), &filter).unwrap();
            assert_eq!(result.items.len(), 1);
            assert_eq!(result.items[0]["asset"]["asset_id"], expected);
        }
        let filter = CabinetFilters {
            central_area: Some("CENTRALE TEST".into()),
            address: Some("via due 1".into()),
            ..Default::default()
        };
        let result = page(rows, &filter).unwrap();
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0]["asset"]["asset_id"], "CAB-2");
    }

    #[test]
    fn same_number_is_disambiguated_by_network_and_central() {
        let rows = vec![
            cabinet_row(
                "ASSET-RAME",
                "10",
                Some("RAME"),
                "CENTRALE TEST 2",
                "Via Test Rame",
            ),
            cabinet_row(
                "ASSET-FTTH",
                "10",
                Some("FTTH"),
                "CENTRALE TEST 2",
                "Via Test Fibra",
            ),
            cabinet_row(
                "ASSET-IBRIDO",
                "10",
                Some("IBRIDO"),
                "CENTRALE TEST 2",
                "Via Test Ibrido",
            ),
            cabinet_row(
                "ASSET-OTHER-CENTRAL",
                "10",
                Some("FTTH"),
                "CENTRALE TEST 1",
                "Via Test Altro",
            ),
            cabinet_row(
                "ASSET-OTHER-NUMBER",
                "100",
                Some("FTTH"),
                "CENTRALE TEST 2",
                "Via Test Cento",
            ),
            cabinet_row(
                "ASSET-LEGACY-FIBRA",
                "12",
                Some("FIBRA"),
                "CENTRALE TEST 2",
                "Via Test Fibra Legacy",
            ),
        ];
        let same_number = CabinetFilters {
            cabinet_number: Some("10".into()),
            central_area: Some("CENTRALE TEST 2".into()),
            ..Default::default()
        };
        let group = page(rows.clone(), &same_number).unwrap();
        assert_eq!(group.items.len(), 3);
        let ids: std::collections::HashSet<_> = group
            .items
            .iter()
            .map(|row| row["asset"]["asset_id"].as_str().unwrap())
            .collect();
        let streets: std::collections::HashSet<_> = group
            .items
            .iter()
            .map(|row| row["asset"]["address"]["street_name"].as_str().unwrap())
            .collect();
        assert_eq!(ids.len(), 3);
        assert_eq!(streets.len(), 3);
        assert!(
            group
                .items
                .iter()
                .all(|row| row["asset"]["geolocation"] == Value::Null)
        );

        let filter = CabinetFilters {
            cabinet_number: Some("10".into()),
            technology: Some(CabinetTechnology::Ftth),
            central_area: Some("centrale test 2".into()),
            ..Default::default()
        };
        let ftth_page = page(rows.clone(), &filter).unwrap();
        assert_eq!(ftth_page.items.len(), 1);
        assert_eq!(ftth_page.items[0]["asset"]["asset_id"], "ASSET-FTTH");
        assert_eq!(
            ftth_page.items[0]["asset"]["address"]["street_name"],
            "Via Test Fibra"
        );
        assert_eq!(ftth_page.items[0]["asset"]["geolocation"], Value::Null);

        let legacy_fibra_filter = CabinetFilters {
            cabinet_number: Some("12".into()),
            technology: Some(CabinetTechnology::Ftth),
            central_area: Some("CENTRALE TEST 2".into()),
            ..Default::default()
        };
        let legacy_fibra = page(rows.clone(), &legacy_fibra_filter).unwrap();
        assert_eq!(legacy_fibra.items.len(), 1);
        assert_eq!(
            legacy_fibra.items[0]["asset"]["asset_id"],
            "ASSET-LEGACY-FIBRA"
        );

        let hybrid_filter = CabinetFilters {
            technology: Some(CabinetTechnology::Ibrido),
            ..filter
        };
        let hybrid = page(rows.clone(), &hybrid_filter).unwrap();
        assert_eq!(hybrid.items.len(), 1);
        assert_eq!(hybrid.items[0]["asset"]["asset_id"], "ASSET-IBRIDO");

        let rame_filter = CabinetFilters {
            technology: Some(CabinetTechnology::Rame),
            cabinet_number: Some("10".into()),
            central_area: Some("CENTRALE TEST 2".into()),
            ..Default::default()
        };
        let rame = page(rows, &rame_filter).unwrap();
        assert_eq!(rame.items.len(), 1);
        assert_eq!(rame.items[0]["asset"]["asset_id"], "ASSET-RAME");
        assert_eq!(
            rame.items[0]["asset"]["address"]["street_name"],
            "Via Test Rame"
        );
    }

    #[test]
    fn empty_filtered_page_still_advances_cursor() {
        let rows: Vec<_> = (0..1001)
            .map(|i| row(&format!("C{i:04}"), Some("RAME"), "Via Uno"))
            .collect();
        let filter = CabinetFilters {
            technology: Some(CabinetTechnology::Ftth),
            ..Default::default()
        };
        let result = page(rows, &filter).unwrap();
        assert!(result.items.is_empty());
        assert_eq!(result.next_after.as_deref(), Some("C0999"));
    }

    #[test]
    fn invalid_stored_technology_is_not_reclassified() {
        let mut bad = row("A", None, "Via Uno");
        bad["asset"]["asset"]["details"]["technology"] = json!(42);
        let filter = CabinetFilters {
            technology: Some(CabinetTechnology::DaVerificare),
            ..Default::default()
        };
        assert!(page(vec![bad.clone()], &filter).unwrap().items.is_empty());
        assert_eq!(
            page(vec![bad], &CabinetFilters::default()).unwrap().items[0]["asset"]["asset"]["details"]
                ["technology"],
            42
        );
    }
}
