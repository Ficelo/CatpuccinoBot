-- Add migration script here
CREATE TABLE messages (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	discord_name VARCHAR(128),
	text TEXT,
	attachment_link TEXT,
    date timestamp
);