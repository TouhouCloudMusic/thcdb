use macros::FieldName;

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
