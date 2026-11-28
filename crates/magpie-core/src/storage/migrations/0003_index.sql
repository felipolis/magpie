-- What local models find in clips, filled in the background while the
-- features that need them are on.

-- The text read from an image, which also goes into its search entry.
ALTER TABLE clips ADD COLUMN image_text TEXT;
-- Whether the image was read, even when it held no text.
ALTER TABLE clips ADD COLUMN image_read INTEGER NOT NULL DEFAULT 0 CHECK (image_read IN (0, 1));

CREATE INDEX clips_unread_images ON clips (copied_at) WHERE kind = 'image' AND image_read = 0;

-- Vectors for search by meaning. Secrets never get one.
CREATE TABLE clip_vectors (
    clip_id INTEGER PRIMARY KEY REFERENCES clips (id) ON DELETE CASCADE,
    -- The model that made the vector: vectors of different models do not compare.
    model TEXT NOT NULL,
    -- Little-endian f32 values of unit length.
    vector BLOB NOT NULL
) STRICT;
