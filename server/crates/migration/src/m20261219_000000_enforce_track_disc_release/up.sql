ALTER TABLE public.release_track
  DROP CONSTRAINT release_track_disc_id_fkey,
  ADD CONSTRAINT release_track_disc_release_fkey
    FOREIGN KEY (disc_id, release_id) REFERENCES public.release_disc (id, release_id);
