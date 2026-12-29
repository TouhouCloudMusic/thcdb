use std::collections::BTreeSet;

use entity::enums::EntityType;
use entity::{
    artist, credit_role, event, label, release, song, song_lyrics, tag,
};
use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use serde_json::Value;

use crate::features::correction::CorrectionDiffEntry;

#[cfg(test)]
mod diff_tests;
#[cfg(all(test, feature = "integration-test"))]
mod tests;

pub async fn find_entity_name(
    conn: &impl ConnectionTrait,
    entity_type: EntityType,
    entity_id: i32,
) -> Result<Option<String>, DbErr> {
    infra_db::trace("correction.find_entity_name", async {
        let name = match entity_type {
            EntityType::Artist => artist::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.name),
            EntityType::Label => label::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.name),
            EntityType::Release => release::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.title),
            EntityType::Song => song::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.title),
            EntityType::Tag => tag::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.name),
            EntityType::Event => event::Entity::find_by_id(entity_id)
                .one(conn)
                .await?
                .map(|model| model.name),
            EntityType::SongLyrics => {
                match song_lyrics::Entity::find_by_id(entity_id)
                    .one(conn)
                    .await?
                {
                    Some(lyrics) => song::Entity::find_by_id(lyrics.song_id)
                        .one(conn)
                        .await?
                        .map(|model| model.title),
                    None => None,
                }
            }
            EntityType::CreditRole => {
                credit_role::Entity::find_by_id(entity_id)
                    .one(conn)
                    .await?
                    .map(|model| model.name)
            }
        };

        Ok(name)
    })
    .await
}

pub fn diff_snapshots(
    before: &Value,
    after: &Value,
) -> Vec<CorrectionDiffEntry> {
    let mut entries = Vec::new();
    diff_walk("", Some(before), Some(after), &mut entries);
    entries
}

fn diff_walk(
    path: &str,
    before: Option<&Value>,
    after: Option<&Value>,
    out: &mut Vec<CorrectionDiffEntry>,
) {
    match (before, after) {
        (Some(Value::Object(before_map)), Some(Value::Object(after_map)))
            if !matches!(path, "dates" | "recording_period") =>
        {
            let mut keys = BTreeSet::new();
            keys.extend(before_map.keys().map(String::as_str));
            keys.extend(after_map.keys().map(String::as_str));
            for key in keys {
                let next = if path.is_empty() {
                    key.to_string()
                } else {
                    format!("{path}.{key}")
                };
                diff_walk(&next, before_map.get(key), after_map.get(key), out);
            }
        }
        _ if before != after => out.push(CorrectionDiffEntry {
            path: format_path(path),
            before: before.cloned(),
            after: after.cloned(),
        }),
        _ => {}
    }
}

fn format_path(path: &str) -> String {
    if path.is_empty() {
        "$".to_string()
    } else {
        path.to_string()
    }
}
