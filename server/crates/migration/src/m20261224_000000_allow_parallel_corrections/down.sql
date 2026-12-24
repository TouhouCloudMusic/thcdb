CREATE UNIQUE INDEX uq_correction_pending_entity
  ON public.correction (entity_type, entity_id)
  WHERE status = 'Pending';
