-- Add migration script here
ALTER TABLE messages
ALTER COLUMN date TYPE VARCHAR(128);
