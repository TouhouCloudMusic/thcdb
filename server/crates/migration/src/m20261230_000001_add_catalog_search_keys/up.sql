ALTER TABLE artist ADD COLUMN search_key text;
ALTER TABLE event ADD COLUMN search_key text;
ALTER TABLE label ADD COLUMN search_key text;
ALTER TABLE "release" ADD COLUMN search_key text;
ALTER TABLE song ADD COLUMN search_key text;
ALTER TABLE tag ADD COLUMN search_key text;

ALTER TABLE artist_alternative_name ADD COLUMN search_key text;
ALTER TABLE event_alternative_name ADD COLUMN search_key text;
ALTER TABLE label_alternative_name ADD COLUMN search_key text;
ALTER TABLE release_alternative_title ADD COLUMN search_key text;
ALTER TABLE song_alternative_title ADD COLUMN search_key text;
ALTER TABLE tag_alternative_name ADD COLUMN search_key text;
