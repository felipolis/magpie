-- A text reader that makes fewer mistakes and also knows Chinese and Japanese:
-- read every image again, which keeps its text meanwhile.
UPDATE clips SET image_read = 0 WHERE kind = 'image';
