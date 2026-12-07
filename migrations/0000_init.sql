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
  id UUID DEFAULT uuidv7() PRIMARY KEY,
  hours real NOT NULL CHECK (hours BETWEEN 0 AND 24),
  quality smallint CHECK (quality BETWEEN 1 AND 5),
  source TEXT NOT NULL CHECK (source = 'manual') DEFAULT 'manual',
  time timestamptz NOT NULL,
  tz text NOT NULL,
  date date NOT NULL GENERATED ALWAYS AS (CAST(time AT TIME ZONE tz AS date)) STORED
);
