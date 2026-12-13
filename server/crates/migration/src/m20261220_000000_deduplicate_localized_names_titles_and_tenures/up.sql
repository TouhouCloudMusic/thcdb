DELETE FROM public.artist_localized_name AS duplicate
USING public.artist_localized_name AS earlier
WHERE duplicate.artist_id = earlier.artist_id
  AND duplicate.language_id = earlier.language_id
  AND duplicate.name = earlier.name
  AND duplicate.id > earlier.id;

ALTER TABLE public.artist_localized_name
  ADD UNIQUE (artist_id, language_id, name);

DELETE FROM public.song_localized_title AS duplicate
USING public.song_localized_title AS earlier
WHERE duplicate.song_id = earlier.song_id
  AND duplicate.language_id = earlier.language_id
  AND duplicate.title = earlier.title
  AND duplicate.id > earlier.id;

ALTER TABLE public.song_localized_title
  ADD UNIQUE (song_id, language_id, title);

DELETE FROM public.artist_membership_tenure AS duplicate
USING public.artist_membership_tenure AS earlier
WHERE duplicate.membership_id = earlier.membership_id
  AND duplicate.join_year IS NOT DISTINCT FROM earlier.join_year
  AND duplicate.leave_year IS NOT DISTINCT FROM earlier.leave_year
  AND duplicate.id > earlier.id;

ALTER TABLE public.artist_membership_tenure
  ADD UNIQUE NULLS NOT DISTINCT (membership_id, join_year, leave_year);
