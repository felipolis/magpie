-- What the assistant says an image shows, which also goes into its search
-- entry, beside the text read from it.
ALTER TABLE clips ADD COLUMN image_description TEXT;
-- Whether the image was described, even when the assistant failed.
ALTER TABLE clips ADD COLUMN image_described INTEGER NOT NULL DEFAULT 0 CHECK (image_described IN (0, 1));

CREATE INDEX clips_undescribed_images ON clips (copied_at) WHERE kind = 'image' AND image_described = 0;
