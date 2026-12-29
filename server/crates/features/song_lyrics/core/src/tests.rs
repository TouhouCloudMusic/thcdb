use super::{
    NewSongLyrics, NewSongLyricsEdit, Snapshot, SongLyricsEditField,
    ValidationError,
};

#[test]
fn creation_counts_each_invalid_field_once() {
    let input = NewSongLyrics {
        song_id: 0,
        language_id: 11,
        content: " ".into(),
        is_main: false,
    };

    let Err(error) = input.validate(false, false) else {
        panic!("Creating lyrics with invalid input should fail");
    };
    assert_eq!(error.reasons().count(), 3);
}

#[test]
fn editing_other_lyrics_preserves_the_main_lyrics()
-> Result<(), ValidationError> {
    let baseline = Snapshot::builder()
        .song_id(4)
        .language_id(5)
        .content("Lyrics".into())
        .main_lyrics_id(Some(2))
        .build();
    let input = NewSongLyricsEdit {
        content: "Updated lyrics".into(),
        is_main: false,
    };

    let proposed = baseline.from_draft(1, input)?;

    assert_eq!(proposed.main_lyrics_id, Some(2));
    Ok(())
}

fn lyrics(main_lyrics_id: Option<i32>, content: &str) -> Snapshot {
    Snapshot::builder()
        .song_id(7)
        .language_id(11)
        .content(content.to_owned())
        .main_lyrics_id(main_lyrics_id)
        .build()
}

#[test]
fn switching_between_other_main_lyrics_leaves_this_lyric_unchanged() {
    let baseline = lyrics(Some(2), "Old");
    let proposed = lyrics(Some(3), "Old");

    assert!(baseline.changes(1, proposed).is_none());
}

#[test]
fn unsetting_the_main_lyric_preserves_its_replacement() {
    let merged = lyrics(Some(1), "Old")
        .merge(lyrics(None, "Edited"), lyrics(Some(2), "Old"));
    assert_eq!(merged.conflicts, []);
    assert_eq!(merged.applied, lyrics(Some(2), "Edited"));
}

#[test]
fn competing_main_lyrics_require_an_explicit_choice() {
    let merged = lyrics(Some(2), "Old")
        .merge(lyrics(Some(1), "Old"), lyrics(Some(3), "Edited"));
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(merged.conflicts[0].fields, [SongLyricsEditField::IsMain]);
    assert_eq!(merged.applied, lyrics(Some(3), "Edited"));
}

#[test]
fn a_content_conflict_still_allows_unsetting_the_main_lyric() {
    let merged = lyrics(Some(1), "Old")
        .merge(lyrics(None, "Proposed"), lyrics(Some(1), "Published"));

    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(merged.conflicts[0].fields, [SongLyricsEditField::Content]);
    assert_eq!(merged.applied, lyrics(None, "Published"));
}
