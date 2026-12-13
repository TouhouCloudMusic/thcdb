ALTER TABLE public.tag_relation
  DROP CONSTRAINT tag_relation_pkey,
  ADD PRIMARY KEY (tag_id, related_tag_id);

-- Start each list in its previous read order. Text uses UTF-8 byte order,
-- and credits without a role sort before credits with a role.
DO $$
DECLARE
  relation RECORD;
BEGIN
  FOR relation IN
    SELECT * FROM (VALUES
      ('release_disc', 'release_id', 'id', 'id'),
      ('release_track', 'release_id', 'id', 'id'),
      ('release_event', 'release_id', 'event_id', 'event_id'),
      ('release_artist', 'release_id', 'artist_id', 'artist_id'),
      ('release_track_artist', 'track_id', 'artist_id', 'artist_id'),
      ('song_artist', 'song_id', 'artist_id', 'artist_id'),
      ('song_credit', 'song_id', 'id', 'artist_id, role_id NULLS FIRST, id'),
      ('label_founder', 'label_id', 'artist_id', 'artist_id'),
      ('artist_membership_role', 'membership_id', 'role_id', 'role_id'),
      ('tag_relation', 'tag_id', 'related_tag_id', 'related_tag_id'),

      ('event_alternative_name', 'event_id', 'id', 'name COLLATE "C", id'),
      ('tag_alternative_name', 'tag_id', 'id', 'name COLLATE "C", id'),

      ('artist_link', 'artist_id', 'id', 'url COLLATE "C", id'),
      ('label_link', 'label_id', 'id', 'url COLLATE "C", id'),
      ('event_link', 'event_id', 'id', 'url COLLATE "C", id'),
      ('song_link', 'song_id', 'id', 'url COLLATE "C", id'),
      ('release_link', 'release_id', 'id', 'url COLLATE "C", id')
    ) AS relations(table_name, owner_id, row_id, sort_order)
  LOOP
    EXECUTE format($sql$
      ALTER TABLE public.%1$I
        ADD COLUMN position INTEGER CHECK (position >= 0);

      WITH ranked AS (
        SELECT %2$I, %3$I,
               row_number() OVER (
                 PARTITION BY %2$I
                 ORDER BY %4$s
               ) - 1 AS position
        FROM public.%1$I
      )
      UPDATE public.%1$I AS target
      SET position = ranked.position
      FROM ranked
      WHERE target.%2$I = ranked.%2$I
        AND target.%3$I = ranked.%3$I;

      ALTER TABLE public.%1$I
        ALTER COLUMN position SET NOT NULL,
        ADD UNIQUE (%2$I, position) DEFERRABLE INITIALLY DEFERRED;
    $sql$,
      relation.table_name, relation.owner_id, relation.row_id, relation.sort_order
    );
  END LOOP;
END
$$;
