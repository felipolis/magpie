-- Lines of words the text reader found in an image but could not read:
-- most likely in another script, for the assistant to transcribe. Back to
-- zero once it has.
ALTER TABLE clips ADD COLUMN image_unread_lines INTEGER NOT NULL DEFAULT 0 CHECK (image_unread_lines >= 0);

CREATE INDEX clips_untranscribed_images ON clips (copied_at) WHERE kind = 'image' AND image_unread_lines > 0;

-- Images read before did not count those lines: read them again, which
-- keeps their text meanwhile and finds the ones in other scripts.
UPDATE clips SET image_read = 0 WHERE kind = 'image';
