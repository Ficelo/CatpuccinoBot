-- Add migration script here
CREATE TABLE agents (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	name VARCHAR(128)
);