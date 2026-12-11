-- Add migration script here
ALTER TABLE messages
RENAME COLUMN date to messages_date;
