CREATE TABLE preferences (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    version INTEGER NOT NULL,
    document TEXT NOT NULL
) STRICT;

CREATE TABLE connections (
    provider_id TEXT PRIMARY KEY,
    connection_id TEXT NOT NULL UNIQUE,
    generation INTEGER NOT NULL CHECK (generation > 0),
    enabled INTEGER NOT NULL CHECK (enabled IN (0, 1))
) STRICT;

-- Highest announced level per confirmed period. Contains no usage numbers.
CREATE TABLE announced_levels (
    connection_id TEXT NOT NULL,
    generation INTEGER NOT NULL,
    bucket_id TEXT NOT NULL,
    slot TEXT NOT NULL,
    duration_seconds INTEGER,
    reset_at INTEGER NOT NULL,
    level TEXT NOT NULL
) STRICT;
