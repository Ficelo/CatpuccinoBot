-- Add migration script here
CREATE TABLE persons (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	discord_name VARCHAR(128),
	ffxiv_name VARCHAR(128),
	ffxiv_surname VARCHAR(128),
	ffxiv_server VARCHAR(128)
);
