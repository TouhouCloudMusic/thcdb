ALTER TABLE artist ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE event ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE label ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE "release" ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE song ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE tag ALTER COLUMN search_key SET NOT NULL;

ALTER TABLE artist_alternative_name ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE event_alternative_name ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE label_alternative_name ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE release_alternative_title ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE song_alternative_title ALTER COLUMN search_key SET NOT NULL;
ALTER TABLE tag_alternative_name ALTER COLUMN search_key SET NOT NULL;

CREATE INDEX idx_artist_search_key_gist
    ON artist USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_event_search_key_gist
    ON event USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_label_search_key_gist
    ON label USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_release_search_key_gist
    ON "release" USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_song_search_key_gist
    ON song USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_tag_search_key_gist
    ON tag USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_artist_alternative_name_search_key_gist
    ON artist_alternative_name USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_event_alternative_name_search_key_gist
    ON event_alternative_name USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_label_alternative_name_search_key_gist
    ON label_alternative_name USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_release_alternative_title_search_key_gist
    ON release_alternative_title USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_song_alternative_title_search_key_gist
    ON song_alternative_title USING gist (lower(search_key) gist_trgm_ops);

CREATE INDEX idx_tag_alternative_name_search_key_gist
    ON tag_alternative_name USING gist (lower(search_key) gist_trgm_ops);
