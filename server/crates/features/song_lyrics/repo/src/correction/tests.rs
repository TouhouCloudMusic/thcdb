use super::{NewSongLyricsEdit, Snapshot, ValidationError, apply_edit};

#[test]
fn editing_other_lyrics_preserves_the_main_lyrics()
-> Result<(), ValidationError> {
    let baseline = Snapshot {
        song_id: 4,
        language_id: 5,
        content: "Lyrics".into(),
        main_lyrics_id: Some(2),
    };
    let input = NewSongLyricsEdit {
        content: "Updated lyrics".into(),
        is_main: false,
    };

    let proposed = apply_edit(&baseline, 1, input)?;

    assert_eq!(proposed.main_lyrics_id, Some(2));
    Ok(())
}
