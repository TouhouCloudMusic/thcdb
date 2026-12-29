use serde_json::{from_value, json};
use song_core::SongForm;

use super::SongInput;

#[test]
fn omitted_or_null_song_lists_are_empty() -> anyhow::Result<()> {
    let with_lists = |value: serde_json::Value| {
        json!({
            "title": "Song",
            "artists": value, "credits": value, "languages": value,
            "localized_titles": value, "links": value, "relations": value,
        })
    };
    for data in [
        json!({"title": "Song"}),
        with_lists(json!(null)),
        with_lists(json!([])),
    ] {
        let input: SongInput = from_value(data.clone())?;
        for form in [SongForm::try_from(input)?, from_value(data)?] {
            assert_eq!(form.artists, []);
            assert_eq!(form.credits, []);
            assert_eq!(form.languages, Vec::<i32>::new());
            assert_eq!(form.localized_titles, []);
            assert!(form.links.is_empty());
            assert!(form.relations.is_empty());
        }
    }
    Ok(())
}

#[test]
fn artists_and_links_reject_null_elements() {
    for field in ["artists", "links"] {
        let data = json!({"title": "Song", (field): [null]});
        assert!(from_value::<SongInput>(data.clone()).is_err(), "{field}");
        assert!(from_value::<SongForm>(data).is_err(), "{field}");
    }
}
