use artist_core::{ArtistForm, NewArtist};
use serde_json::{from_value, json};

use super::ArtistInput;

#[test]
fn unrecognized_date_fields_cannot_silently_clear_the_dates() {
    let date = json!({"value": "2025-02-01", "precision": "Day"});
    for input in [
        json!({"name": "Artist", "artist_type": "Solo", "start_date": date}),
        json!({"name": "Artist", "artist_type": "Solo", "dates": {"start_date": date}}),
    ] {
        assert!(from_value::<ArtistInput>(input).is_err());
    }
}

#[test]
fn omitted_null_and_empty_lists_produce_empty_collections() -> anyhow::Result<()>
{
    let artist = json!({"name": "Artist", "artist_type": "Solo"});
    let with_lists = |value: serde_json::Value| {
        json!({
            "name": "Artist", "artist_type": "Solo",
            "aliases": value, "text_aliases": value, "links": value,
            "localized_names": value, "memberships": value,
        })
    };
    for data in [artist, with_lists(json!(null)), with_lists(json!([]))] {
        let input: ArtistInput = from_value(data.clone())?;
        for form in [ArtistForm::try_from(input)?, from_value(data)?] {
            let artist = NewArtist::try_from(form)?;
            assert_eq!(artist.alias_ids(), &[] as &[i32]);
            assert!(artist.text_aliases().is_empty());
            assert_eq!(artist.links(), &[] as &[String]);
            assert_eq!(artist.localized_names(), []);
            assert!(artist.memberships().is_empty());
        }
    }
    Ok(())
}

#[test]
fn aliases_and_links_reject_null_elements() {
    for field in ["aliases", "text_aliases", "links"] {
        let data =
            json!({"name": "Artist", "artist_type": "Solo", (field): [null]});
        assert!(from_value::<ArtistInput>(data.clone()).is_err(), "{field}");
        assert!(from_value::<ArtistForm>(data).is_err(), "{field}");
    }
}
