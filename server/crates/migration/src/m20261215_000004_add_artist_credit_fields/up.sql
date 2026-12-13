ALTER TABLE public.release_artist
  ADD COLUMN credit_name TEXT,
  ADD COLUMN join_phrase TEXT;

ALTER TABLE public.release_track_artist
  ADD COLUMN credit_name TEXT,
  ADD COLUMN join_phrase TEXT;

ALTER TABLE public.song_artist
  ADD COLUMN credit_name TEXT,
  ADD COLUMN join_phrase TEXT;
