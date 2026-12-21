DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM information_schema.columns
    WHERE table_schema = current_schema() AND table_name = 'messages' AND column_name = 'date'
  ) AND NOT EXISTS (
    SELECT 1 FROM information_schema.columns
    WHERE table_schema = current_schema() AND table_name = 'messages' AND column_name = 'messages_date'
  ) THEN
    ALTER TABLE messages RENAME COLUMN date TO messages_date;
  ELSIF NOT EXISTS (
    SELECT 1 FROM information_schema.columns
    WHERE table_schema = current_schema() AND table_name = 'messages' AND column_name = 'messages_date'
  ) THEN
    ALTER TABLE messages ADD COLUMN messages_date VARCHAR(128);
  END IF;
END $$;