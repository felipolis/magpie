-- An image gets a second vector, made from its words (the text read from it
-- and its description), beside the one made from the image itself: searching
-- in any language finds what an image says better through text.
CREATE TABLE clip_vectors_by_source (
    clip_id INTEGER NOT NULL REFERENCES clips (id) ON DELETE CASCADE,
    -- 'content': made from the clip itself, its text or its image.
    -- 'image_words': made from the words found in an image.
    source TEXT NOT NULL CHECK (source IN ('content', 'image_words')),
    -- The model that made the vector: vectors of different models do not compare.
    model TEXT NOT NULL,
    -- Little-endian f32 values of unit length.
    vector BLOB NOT NULL,
    PRIMARY KEY (clip_id, source)
) STRICT;

INSERT INTO clip_vectors_by_source (clip_id, source, model, vector)
SELECT clip_id, 'content', model, vector FROM clip_vectors;

DROP TABLE clip_vectors;
ALTER TABLE clip_vectors_by_source RENAME TO clip_vectors;
