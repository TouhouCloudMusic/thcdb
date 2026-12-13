DO $$
DECLARE
  invalid_id INTEGER;
BEGIN
  SELECT membership.id INTO invalid_id
  FROM public.artist_membership AS membership
  JOIN public.artist AS person ON person.id = membership.member_id
  JOIN public.artist AS band ON band.id = membership.group_id
  WHERE person.artist_type <> 'Solo' OR band.artist_type <> 'Multiple'
  LIMIT 1;

  IF FOUND THEN
    RAISE EXCEPTION
      'Membership % requires manual migration: expected a solo artist in a group',
      invalid_id;
  END IF;
END
$$;

ALTER TABLE public.artist_membership
  ADD UNIQUE (member_id, group_id),
  ADD CHECK (member_id <> group_id),
  ADD COLUMN member_position INTEGER CHECK (member_position >= 0),
  ADD COLUMN group_position INTEGER CHECK (group_position >= 0);

-- A group orders its members, and each member orders their groups.
WITH ranked AS (
  SELECT id,
         row_number() OVER (PARTITION BY group_id ORDER BY member_id) - 1 AS member_position,
         row_number() OVER (PARTITION BY member_id ORDER BY group_id) - 1 AS group_position
  FROM public.artist_membership
)
UPDATE public.artist_membership AS target
SET member_position = ranked.member_position,
    group_position = ranked.group_position
FROM ranked
WHERE target.id = ranked.id;

ALTER TABLE public.artist_membership
  ALTER COLUMN member_position SET NOT NULL,
  ALTER COLUMN group_position SET NOT NULL,
  ADD UNIQUE (group_id, member_position) DEFERRABLE INITIALLY DEFERRED,
  ADD UNIQUE (member_id, group_position) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE public.song_relation
  ADD COLUMN source_position INTEGER CHECK (source_position >= 0),
  ADD COLUMN derived_position INTEGER CHECK (derived_position >= 0);

-- Each endpoint orders the songs at the other end of the relation.
WITH ranked AS (
  SELECT id,
         row_number() OVER (
           PARTITION BY derived_id
           ORDER BY source_id, relation_type
         ) - 1 AS source_position,
         row_number() OVER (
           PARTITION BY source_id
           ORDER BY derived_id, relation_type
         ) - 1 AS derived_position
  FROM public.song_relation
)
UPDATE public.song_relation AS target
SET source_position = ranked.source_position,
    derived_position = ranked.derived_position
FROM ranked
WHERE target.id = ranked.id;

ALTER TABLE public.song_relation
  ALTER COLUMN source_position SET NOT NULL,
  ALTER COLUMN derived_position SET NOT NULL,
  ADD UNIQUE (derived_id, source_position) DEFERRABLE INITIALLY DEFERRED,
  ADD UNIQUE (source_id, derived_position) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE public.artist_alias
  ADD COLUMN first_position INTEGER CHECK (first_position >= 0),
  ADD COLUMN second_position INTEGER CHECK (second_position >= 0);

-- An artist's aliases span both sides of the canonical (first_id, second_id) pair.
WITH aliases AS (
  SELECT first_id AS artist_id, second_id AS alias_id FROM public.artist_alias
  UNION ALL
  SELECT second_id, first_id FROM public.artist_alias
), ranked AS (
  SELECT artist_id, alias_id,
         row_number() OVER (PARTITION BY artist_id ORDER BY alias_id) - 1 AS position
  FROM aliases
)
UPDATE public.artist_alias AS target
SET first_position = a.position,
    second_position = b.position
FROM ranked AS a
JOIN ranked AS b ON b.artist_id = a.alias_id AND b.alias_id = a.artist_id
WHERE target.first_id = a.artist_id AND target.second_id = a.alias_id;

-- The writer locks the artist when assigning positions across the two columns.
ALTER TABLE public.artist_alias
  ALTER COLUMN first_position SET NOT NULL,
  ALTER COLUMN second_position SET NOT NULL,
  ADD UNIQUE (first_id, first_position) DEFERRABLE INITIALLY DEFERRED,
  ADD UNIQUE (second_id, second_position) DEFERRABLE INITIALLY DEFERRED;
