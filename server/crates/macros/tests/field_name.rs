use macros::{FieldName, MergedFields};
use serde::Serialize;
use serde_json::json;
use utoipa::PartialSchema;

#[derive(Serialize, MergedFields)]
#[merge(base_name = Release)]
struct Edit {
    title: String,
    #[schema(example = "single")]
    r#type: String,
    end_date: Option<String>,
}

#[test]
fn merged_fields_omit_conflicts_and_keep_explicit_nulls() {
    let edit = Edit {
        title: "old".into(),
        r#type: "single".into(),
        end_date: None,
    };
    let merged =
        edit.into_merged(|field| matches!(field, ReleaseEditField::Title));

    assert_eq!(json!(merged), json!({"type": "single", "end_date": null}));
}

#[test]
fn field_names_match_the_serialized_keys_and_schema() {
    let names = json!(["title", "type", "end_date"]);
    assert_eq!(
        json!([
            ReleaseEditField::Title,
            ReleaseEditField::Type,
            ReleaseEditField::EndDate
        ]),
        names
    );
    assert_eq!(json!(ReleaseEditField::schema())["enum"], names);
}

#[test]
fn merged_schema_makes_fields_optional_and_preserves_nullability() {
    let schema = json!(MergedRelease::schema());
    assert!(schema.get("required").is_none());
    assert_eq!(
        schema["properties"]["type"],
        json!({"type": "string", "example": "single"})
    );
    assert_eq!(
        schema["properties"]["end_date"]["type"],
        json!(["string", "null"])
    );
}

#[test]
fn schema_override_preserves_the_original_collection() {
    #[derive(Serialize)]
    struct Names(Vec<String>);

    #[derive(Serialize, MergedFields)]
    #[merge(base_name = Names)]
    struct EditNames {
        #[schema(min_items = 1, value_type = Vec<String>)]
        names: Names,
    }

    let edit = EditNames {
        names: Names(vec!["alias".into()]),
    };
    let merged = edit.into_merged(|_| false);
    assert_eq!(json!(merged), json!({"names": ["alias"]}));
    assert_eq!(
        json!(MergedNames::schema())["properties"]["names"],
        json!({
            "type": "array",
            "minItems": 1,
            "items": {"type": "string"}
        })
    );
}

#[derive(FieldName)]
#[field_name(name = Column)]
pub struct Row {
    #[field_name(rename = "release_type")]
    pub r#type: String,
    #[field_name(skip)]
    pub release_type: i32,
}

#[test]
fn column_aliases_use_the_configured_field_names() {
    assert_eq!(Column::ReleaseType.as_str(), "release_type");
}
