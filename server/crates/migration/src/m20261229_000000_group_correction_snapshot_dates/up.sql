CREATE FUNCTION pg_temp.group_dates(
  snapshot jsonb,
  start_key text,
  end_key text,
  range_key text
) RETURNS jsonb LANGUAGE sql STRICT AS $$
  SELECT CASE
    -- Creation submissions have an empty baseline. Keep it as {}.
    WHEN NOT (snapshot ? start_key OR snapshot ? end_key) THEN
      snapshot
    ELSE
      (snapshot - start_key - end_key) || jsonb_build_object(
        range_key,
        NULLIF(
          jsonb_build_object(
            'start', snapshot -> start_key,
            'end',   snapshot -> end_key
          ),
          '{"start": null, "end": null}'::jsonb
        )
      )
  END
$$;

WITH date_keys (entity_type, start_key, end_key, range_key) AS (
  VALUES
    ('Artist',  'start_date',           'end_date',           'dates'),
    ('Event',   'start_date',           'end_date',           'dates'),
    ('Label',   'founded_date',         'dissolved_date',     'dates'),
    ('Release', 'recording_date_start', 'recording_date_end', 'recording_period')
)
UPDATE public.correction_submission AS s
SET baseline_snapshot = pg_temp.group_dates(
        s.baseline_snapshot,
        date_keys.start_key,
        date_keys.end_key,
        date_keys.range_key
      ),
    proposed_snapshot = pg_temp.group_dates(
        s.proposed_snapshot,
        date_keys.start_key,
        date_keys.end_key,
        date_keys.range_key
      )
FROM public.correction AS c
JOIN date_keys ON c.entity_type::text = date_keys.entity_type
WHERE s.correction_id = c.id;

DROP FUNCTION pg_temp.group_dates(jsonb, text, text, text);
