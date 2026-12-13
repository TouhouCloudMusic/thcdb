ALTER TABLE public.release_track
  DROP CONSTRAINT release_track_disc_release_fkey,
  ADD CONSTRAINT release_track_disc_id_fkey
    FOREIGN KEY (disc_id) REFERENCES public.release_disc (id);
