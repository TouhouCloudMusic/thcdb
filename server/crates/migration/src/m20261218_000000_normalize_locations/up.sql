UPDATE public.artist
SET start_location_country = NULLIF(start_location_country, ''),
    start_location_province = NULLIF(start_location_province, ''),
    start_location_city = NULLIF(start_location_city, ''),
    current_location_country = NULLIF(current_location_country, ''),
    current_location_province = NULLIF(current_location_province, ''),
    current_location_city = NULLIF(current_location_city, '')
WHERE '' IN (
  start_location_country, start_location_province, start_location_city,
  current_location_country, current_location_province, current_location_city
);

ALTER TABLE public.artist
  ADD CONSTRAINT ck_artist_start_location_country_nonblank
    CHECK (start_location_country COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_artist_start_location_province_nonblank
    CHECK (start_location_province COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_artist_start_location_city_nonblank
    CHECK (start_location_city COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_artist_current_location_country_nonblank
    CHECK (current_location_country COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_artist_current_location_province_nonblank
    CHECK (current_location_province COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_artist_current_location_city_nonblank
    CHECK (current_location_city COLLATE pg_unicode_fast ~ '\S');

UPDATE public.event
SET location_country = NULLIF(location_country, ''),
    location_province = NULLIF(location_province, ''),
    location_city = NULLIF(location_city, '')
WHERE '' IN (location_country, location_province, location_city);

ALTER TABLE public.event
  ADD CONSTRAINT ck_event_location_country_nonblank
    CHECK (location_country COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_event_location_province_nonblank
    CHECK (location_province COLLATE pg_unicode_fast ~ '\S'),
  ADD CONSTRAINT ck_event_location_city_nonblank
    CHECK (location_city COLLATE pg_unicode_fast ~ '\S');
