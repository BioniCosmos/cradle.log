CREATE TABLE misc (
  id uuid DEFAULT uuidv7() PRIMARY KEY,
  mood smallint CHECK (mood BETWEEN 1 AND 5),
  behaviours text[] NOT NULL,
  notes text NOT NULL,
  time timestamptz NOT NULL,
  tz text NOT NULL,
  date date NOT NULL GENERATED ALWAYS AS (CAST(time AT TIME ZONE tz AS date)) STORED
);

CREATE TABLE sleep (
  id uuid DEFAULT uuidv7() PRIMARY KEY,
  hours real NOT NULL CHECK (hours BETWEEN 0 AND 24),
  quality smallint CHECK (quality BETWEEN 1 AND 5),
  source text NOT NULL CHECK (source = 'manual'),
  time timestamptz NOT NULL,
  tz text NOT NULL,
  date date NOT NULL GENERATED ALWAYS AS (CAST(time AT TIME ZONE tz AS date)) STORED
);

CREATE TABLE episodes (
  id uuid DEFAULT uuidv7() PRIMARY KEY,
  diseases text[] NOT NULL,
  status text NOT NULL CHECK (status IN ('active', 'recovering', 'resolved')),
  start_time timestamptz NOT NULL,
  end_time timestamptz,
  tz text NOT NULL,
  start_date date NOT NULL GENERATED ALWAYS AS (CAST(start_time AT TIME ZONE tz AS date)) STORED,
  end_date date GENERATED ALWAYS AS (CAST(end_time AT TIME ZONE tz AS date)) STORED
);

CREATE TABLE condition (
  id uuid DEFAULT uuidv7() PRIMARY KEY,
  symptoms text[] NOT NULL CHECK (symptoms <> '{}'),
  pain smallint NOT NULL CHECK (pain BETWEEN 1 AND 10),
  episode_id uuid NOT NULL REFERENCES episodes ON DELETE CASCADE,
  time timestamptz NOT NULL,
  tz text NOT NULL,
  date date NOT NULL GENERATED ALWAYS AS (CAST(time AT TIME ZONE tz AS date)) STORED
);

CREATE TABLE care (
  id uuid DEFAULT uuidv7() PRIMARY KEY,
  medications text[] NOT NULL,
  treatments text[] NOT NULL,
  episode_id uuid NOT NULL REFERENCES episodes ON DELETE CASCADE,
  time timestamptz NOT NULL,
  tz text NOT NULL,
  date date NOT NULL GENERATED ALWAYS AS (CAST(time AT TIME ZONE tz AS date)) STORED,
  CHECK (medications <> '{}' OR treatments <> '{}')
);
