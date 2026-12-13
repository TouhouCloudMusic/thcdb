use serde::Deserialize;
use song_lyrics_repo::mutation::{NewSongLyrics, NewSongLyricsEdit};

#[derive(Deserialize)]
pub(super) struct SongLyricsInput {
    song_id: i32,
    language_id: i32,
    content: String,
    is_main: bool,
}

impl From<SongLyricsInput> for NewSongLyrics {
    fn from(input: SongLyricsInput) -> Self {
        Self {
            song_id: input.song_id,
            language_id: input.language_id,
            content: input.content,
            is_main: input.is_main,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EditSongLyricsInput {
    content: String,
    is_main: bool,
}

impl From<EditSongLyricsInput> for NewSongLyricsEdit {
    fn from(input: EditSongLyricsInput) -> Self {
        Self {
            content: input.content,
            is_main: input.is_main,
        }
    }
}
