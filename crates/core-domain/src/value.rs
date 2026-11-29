use serde::{Deserialize, Serialize};

/// Canonical wire representation of one result cell.
///
/// Rules:
/// - `int8` and `numeric` NEVER travel as JSON numbers; JavaScript loses
///   precision above `2^53`.
/// - An unknown type OID degrades to a single [`Cell::Unsupported`] cell and
///   never fails the whole query.
/// - `NULL` is distinct from an empty string.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Cell {
    Null,
    Text { value: String },
    Number { raw: String },
    Bool { value: bool },
    Json { value: serde_json::Value },
    Bytes { hex_prefix: String, len: usize },
    Unsupported { oid: u32, type_name: String },
}

/// Column metadata required to render results faithfully.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub name: String,
    pub type_oid: u32,
    pub type_name: String,
    /// Renders `numeric(12,2)` and `varchar(32)` correctly.
    pub typmod: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_is_not_empty_string() {
        let null = serde_json::to_string(&Cell::Null).expect("serializable");
        let empty = serde_json::to_string(&Cell::Text {
            value: String::new(),
        })
        .expect("serializable");
        assert_ne!(null, empty);
    }

    #[test]
    fn bigint_survives_as_string() {
        let cell = Cell::Number {
            raw: "9007199254740993".into(), // 2^53 + 1
        };
        let json = serde_json::to_string(&cell).expect("serializable");
        assert!(json.contains("\"9007199254740993\""));
    }

    #[test]
    fn unknown_oid_degrades_to_placeholder() {
        let cell = Cell::Unsupported {
            oid: 99_999,
            type_name: "public.geometry".into(),
        };
        let json = serde_json::to_value(&cell).expect("serializable");
        assert_eq!(json["kind"], "unsupported");
        assert_eq!(json["oid"], 99_999);
    }

    #[test]
    fn cell_round_trips_through_json() {
        let cases = [
            Cell::Null,
            Cell::Text {
                value: "hello".into(),
            },
            Cell::Number {
                raw: "123.45".into(),
            },
            Cell::Bool { value: true },
            Cell::Json {
                value: serde_json::json!({"a": 1}),
            },
            Cell::Bytes {
                hex_prefix: "deadbeef".into(),
                len: 4,
            },
            Cell::Unsupported {
                oid: 1,
                type_name: "unknown".into(),
            },
        ];

        for cell in cases {
            let encoded = serde_json::to_string(&cell).expect("serializable");
            let decoded: Cell = serde_json::from_str(&encoded).expect("deserializable");
            assert_eq!(cell, decoded);
        }
    }
}
