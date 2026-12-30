UPDATE correction_submission AS submission
SET baseline_snapshot =
        submission.baseline_snapshot - 'search_terms',
    proposed_snapshot =
        submission.proposed_snapshot - 'search_terms'
FROM correction
WHERE correction.id = submission.correction_id
    AND correction.entity_type IN ('Label', 'Release', 'Song');

ALTER TABLE artist ADD COLUMN text_alias text[];

UPDATE artist
SET text_alias = aliases.names
FROM (
    SELECT artist_id, array_agg(name ORDER BY position) AS names
    FROM artist_alternative_name
    WHERE language_id IS NULL
    GROUP BY artist_id
) AS aliases
WHERE artist.id = aliases.artist_id;

DROP INDEX uq_artist_alternative_name_localization;

DELETE FROM artist_alternative_name WHERE language_id IS NULL;

ALTER TABLE artist_alternative_name
    DROP COLUMN position,
    ALTER COLUMN language_id SET NOT NULL;

ALTER INDEX idx_artist_alternative_name_gist RENAME TO idx_artist_localized_name_gist;

ALTER TABLE artist_alternative_name RENAME TO artist_localized_name;

ALTER TABLE artist_localized_name
    RENAME CONSTRAINT artist_alternative_name_pkey TO artist_localized_name_pkey;

ALTER TABLE artist_localized_name ADD UNIQUE (artist_id, language_id, name);

DROP INDEX uq_label_alternative_name_localization;

DELETE FROM label_alternative_name WHERE language_id IS NULL;

ALTER TABLE label_alternative_name
    DROP COLUMN position,
    DROP COLUMN id,
    ALTER COLUMN language_id SET NOT NULL;

ALTER INDEX idx_label_alternative_name_gist RENAME TO idx_label_localized_name_gist;

ALTER TABLE label_alternative_name RENAME TO label_localized_name;

ALTER TABLE label_localized_name ADD PRIMARY KEY (label_id, language_id, name);

DROP INDEX uq_release_alternative_title_localization;

DELETE FROM release_alternative_title WHERE language_id IS NULL;

ALTER TABLE release_alternative_title
    DROP COLUMN position,
    DROP COLUMN id,
    ALTER COLUMN language_id SET NOT NULL;

ALTER INDEX idx_release_alternative_title_gist RENAME TO idx_release_localized_title_gist;

ALTER TABLE release_alternative_title RENAME TO release_localized_title;

ALTER TABLE release_localized_title ADD PRIMARY KEY (release_id, language_id, title);

DROP INDEX uq_song_alternative_title_localization;

DELETE FROM song_alternative_title WHERE language_id IS NULL;

ALTER TABLE song_alternative_title
    DROP COLUMN position,
    ALTER COLUMN language_id SET NOT NULL;

ALTER INDEX idx_song_alternative_title_gist RENAME TO idx_song_localized_title_gist;

ALTER TABLE song_alternative_title RENAME TO song_localized_title;

ALTER TABLE song_localized_title
    RENAME CONSTRAINT song_alternative_title_pkey TO song_localized_title_pkey;

ALTER TABLE song_localized_title ADD UNIQUE (song_id, language_id, title);
