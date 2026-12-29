pub use NewSongLyricsEdit as EditData;
use catalog_model::merge::Merge;
use domain::validation::ValidationError;
use serde::{Deserialize, Serialize};
use three_way::ThreeWay;
use utoipa::ToSchema;

#[cfg(test)]
mod tests;

fn content_errors(content: &str) -> Vec<String> {
    if content.trim().is_empty() {
        vec!["Content is empty".to_owned()]
    } else {
        Vec::new()
    }
}

#[derive(Clone, Debug, Deserialize, ToSchema)]
pub struct NewSongLyrics {
    pub song_id: i32,
    pub language_id: i32,
    pub content: String,
    pub is_main: bool,
}

impl NewSongLyrics {
    pub fn valid_song_id(&self) -> Option<i32> {
        (self.song_id > 0).then_some(self.song_id)
    }

    pub fn valid_language_id(&self) -> Option<i32> {
        (self.language_id > 0).then_some(self.language_id)
    }

    pub fn validate(
        &self,
        song_exists: bool,
        language_exists: bool,
    ) -> Result<(), ValidationError> {
        let mut reasons = content_errors(&self.content);
        if self.valid_song_id().is_none() {
            reasons.push(format!("Invalid Song Id: {}", self.song_id));
        }
        if self.valid_language_id().is_none() {
            reasons.push(format!("Invalid Language Id: {}", self.language_id));
        }
        if self.valid_song_id().is_some() && !song_exists {
            reasons.push("Lyrics refer to an unknown song".to_owned());
        }
        if self.valid_language_id().is_some() && !language_exists {
            reasons.push("Lyrics refer to an unknown language".to_owned());
        }
        ValidationError::from_reasons(reasons)
    }
}

#[derive(
    Clone, Debug, Deserialize, Serialize, ToSchema, macros::MergedFields,
)]
#[merge(base_name = SongLyrics)]
#[serde(deny_unknown_fields)]
pub struct NewSongLyricsEdit {
    pub content: String,
    pub is_main: bool,
}

impl NewSongLyricsEdit {
    fn validate(&self) -> Result<(), ValidationError> {
        ValidationError::from_reasons(content_errors(&self.content))
    }
}

#[derive(
    Debug, PartialEq, Eq, Serialize, Deserialize, macros::Getters, bon::Builder,
)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(copy)]
    song_id: i32,
    language_id: i32,
    content: String,
    main_lyrics_id: Option<i32>,
}

impl Snapshot {
    pub fn validate_target(
        &self,
        song_id: i32,
        language_id: i32,
    ) -> Result<(), ValidationError> {
        if self.song_id == song_id && self.language_id == language_id {
            Ok(())
        } else {
            Err(ValidationError::new("Invalid correction baseline"))
        }
    }

    pub fn into_edit_data(self, lyrics_id: i32) -> NewSongLyricsEdit {
        NewSongLyricsEdit {
            content: self.content,
            is_main: self.main_lyrics_id == Some(lyrics_id),
        }
    }

    pub fn changes(self, lyrics_id: i32, proposed: Self) -> Option<Changes> {
        let baseline = self.into_edit_data(lyrics_id);
        let proposed = proposed.into_edit_data(lyrics_id);
        let content =
            (baseline.content != proposed.content).then_some(proposed.content);
        let is_main =
            (baseline.is_main != proposed.is_main).then_some(proposed.is_main);

        if content.is_none() && is_main.is_none() {
            None
        } else {
            Some(Changes { content, is_main })
        }
    }

    pub fn from_draft(
        &self,
        lyrics_id: i32,
        input: NewSongLyricsEdit,
    ) -> Result<Snapshot, ValidationError> {
        input.validate()?;
        let NewSongLyricsEdit { content, is_main } = input;
        let main_lyrics_id = if is_main {
            Some(lyrics_id)
        } else {
            self.main_lyrics_id.filter(|id| *id != lyrics_id)
        };

        Ok(Snapshot::builder()
            .song_id(self.song_id)
            .language_id(self.language_id)
            .content(content)
            .main_lyrics_id(main_lyrics_id)
            .build())
    }

    pub fn merge(
        &self,
        proposed: Self,
        current: Self,
    ) -> Merge<Self, SongLyricsEditField> {
        use SongLyricsEditField as Field;

        Merge::run(|ctx| {
            let versions = ThreeWay::new(self, &proposed, &current);
            let apply_content = ctx.should_use_proposed_value(
                [Field::Content],
                versions.map(|s| &s.content),
            );

            let ids = versions.map(|s| s.main_lyrics_id);
            // Unsetting this lyric cannot unset a different main lyric
            // selected since the proposal was submitted.
            let main_lyrics_id =
                if ids.proposed.is_none() && ids.base != ids.current {
                    Some(ids.current)
                } else {
                    ids.merge_value()
                };
            let main_lyrics_id = ctx.group([Field::IsMain], main_lyrics_id);

            let mut applied = current;
            if apply_content {
                applied.content = proposed.content;
            }
            applied.main_lyrics_id =
                main_lyrics_id.unwrap_or(applied.main_lyrics_id);

            applied
        })
    }
}

pub struct Changes {
    pub content: Option<String>,
    pub is_main: Option<bool>,
}
