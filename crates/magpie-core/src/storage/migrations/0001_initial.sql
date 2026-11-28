-- Applications that content was copied from.
CREATE TABLE sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    -- Executable path or bundle id: stable across launches.
    identity TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    icon_png BLOB
) STRICT;

-- One row per distinct content. Kept light so lists never read payloads.
CREATE TABLE clips (
    -- Never reused, so anything cached under a clip id stays valid.
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL CHECK (kind IN ('text', 'link', 'image', 'files')),
    -- Digest of the content: copying it again refreshes this row.
    fingerprint BLOB NOT NULL UNIQUE,
    summary TEXT NOT NULL,
    has_formatting INTEGER NOT NULL CHECK (has_formatting IN (0, 1)),
    image_width INTEGER,
    image_height INTEGER,
    file_count INTEGER NOT NULL CHECK (file_count >= 0),
    size_bytes INTEGER NOT NULL CHECK (size_bytes >= 0),
    source_id INTEGER REFERENCES sources (id) ON DELETE SET NULL,
    pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
    -- Milliseconds since the Unix epoch.
    created_at INTEGER NOT NULL,
    copied_at INTEGER NOT NULL,
    copy_count INTEGER NOT NULL DEFAULT 1
) STRICT;

CREATE INDEX clips_by_copied_at ON clips (copied_at DESC, id DESC);
CREATE INDEX clips_by_source ON clips (source_id);

-- The stored formats of each clip, read only to preview or copy it back.
CREATE TABLE clip_payloads (
    clip_id INTEGER PRIMARY KEY REFERENCES clips (id) ON DELETE CASCADE,
    text TEXT,
    html TEXT,
    rtf BLOB,
    image_png BLOB,
    thumbnail_png BLOB,
    -- JSON array of paths.
    files TEXT NOT NULL
) STRICT;

-- Search index; its rowid is the clip id. Trigrams match any part of a word,
-- ignoring case and accents.
CREATE VIRTUAL TABLE clip_search USING fts5 (
    content,
    source,
    tokenize = 'trigram remove_diacritics 1'
);

-- Rows are added by the application, which owns the indexed text; removals
-- follow the clips table so bulk deletions never leave stale entries.
CREATE TRIGGER clips_remove_from_search AFTER DELETE ON clips
BEGIN
    DELETE FROM clip_search WHERE rowid = old.id;
END;

CREATE TRIGGER sources_rename_in_search AFTER UPDATE OF name ON sources
BEGIN
    UPDATE clip_search SET source = new.name
    WHERE rowid IN (SELECT id FROM clips WHERE source_id = new.id);
END;

-- The user's settings, as a single JSON document.
CREATE TABLE settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    document TEXT NOT NULL
) STRICT;
