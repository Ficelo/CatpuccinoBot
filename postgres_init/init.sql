CREATE TABLE person (
	id SERIAL PRIMARY KEY,
	discord_name VARCHAR(128),
	ffxiv_name VARCHAR(128),
	ffxiv_surname VARCHAR(128),
	ffxiv_server VARCHAR(128)
);

CREATE TABLE message (
	id SERIAL PRIMARY KEY,
	discord_name VARCHAR(128),
	text, -- Get a type for here
	attachment_link -- Also get a type for here
);

CREATE TABLE agent (
	id SERIAL PRIMARY KEY,
	name VARCHAR(128)
);

-- some sort of join table between person, message and agent for procs
-- table for quotes

