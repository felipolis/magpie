-- What a text clip is and whether it is a secret, as magpie-detect sees them.
ALTER TABLE clips ADD COLUMN content_type TEXT;
ALTER TABLE clips ADD COLUMN sensitive TEXT;
-- Clips recorded before detection existed are examined once, when the
-- history opens; new clips are examined as they are recorded.
ALTER TABLE clips ADD COLUMN detected INTEGER NOT NULL DEFAULT 0 CHECK (detected IN (0, 1));

CREATE INDEX clips_by_sensitive ON clips (sensitive) WHERE sensitive IS NOT NULL;
