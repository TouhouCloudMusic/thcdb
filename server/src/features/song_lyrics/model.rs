use entity::enums::EntityType;
use song_lyrics_repo::mutation::{NewSongLyrics, NewSongLyricsEdit};

use crate::features::correction::CorrectionEntity;

impl CorrectionEntity for NewSongLyrics {
    fn entity_type() -> EntityType {
        EntityType::SongLyrics
    }
}

impl CorrectionEntity for NewSongLyricsEdit {
    fn entity_type() -> EntityType {
        EntityType::SongLyrics
    }
}
