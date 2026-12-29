CREATE FUNCTION pg_temp.ungroup_dates(snapshot jsonb, start_key text, end_key text, range_key text)
RETURNS jsonb LANGUAGE sql STRICT AS $$
  SELECT CASE
    WHEN snapshot ? range_key THEN (snapshot - range_key) || jsonb_build_object(
      start_key, snapshot -> range_key -> 'start',
      end_key, snapshot -> range_key -> 'end'
    )
    -- Creation submissions have an empty object as their baseline.
    ELSE snapshot
  END
$$;

UPDATE public.correction_submission AS s
SET baseline_snapshot = pg_temp.ungroup_dates(s.baseline_snapshot, start_key, end_key, range_key),
    proposed_snapshot = pg_temp.ungroup_dates(s.proposed_snapshot, start_key, end_key, range_key)
FROM public.correction AS c
JOIN (VALUES
  ('Artist', 'start_date', 'end_date', 'dates'),
  ('Event', 'start_date', 'end_date', 'dates'),
  ('Label', 'founded_date', 'dissolved_date', 'dates'),
  ('Release', 'recording_date_start', 'recording_date_end', 'recording_period')
) AS keys(entity_type, start_key, end_key, range_key)
  ON c.entity_type::text = keys.entity_type
WHERE s.correction_id = c.id;

DROP FUNCTION pg_temp.ungroup_dates(jsonb, text, text, text);
