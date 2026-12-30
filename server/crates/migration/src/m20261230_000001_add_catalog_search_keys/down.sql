ALTER TABLE artist DROP COLUMN search_key;
ALTER TABLE event DROP COLUMN search_key;
ALTER TABLE label DROP COLUMN search_key;
ALTER TABLE "release" DROP COLUMN search_key;
ALTER TABLE song DROP COLUMN search_key;
ALTER TABLE tag DROP COLUMN search_key;

ALTER TABLE artist_alternative_name DROP COLUMN search_key;
ALTER TABLE event_alternative_name DROP COLUMN search_key;
ALTER TABLE label_alternative_name DROP COLUMN search_key;
ALTER TABLE release_alternative_title DROP COLUMN search_key;
ALTER TABLE song_alternative_title DROP COLUMN search_key;
ALTER TABLE tag_alternative_name DROP COLUMN search_key;
