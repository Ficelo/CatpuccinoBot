CREATE TABLE persons (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	discord_name VARCHAR(128),
	ffxiv_name VARCHAR(128),
	ffxiv_surname VARCHAR(128),
	ffxiv_server VARCHAR(128)
);

CREATE TABLE messages (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	discord_name VARCHAR(128),
	text TEXT,
	attachment_link TEXT
);

CREATE TABLE agents (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	name VARCHAR(128)
);

CREATE TABLE procs (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	person_id int,
	CONSTRAINT fk_person FOREIGN KEY (person_id) REFERENCES persons(id),
	message_id int,
	CONSTRAINT fk_message FOREIGN KEY (message_id) REFERENCES messages(id),
	agent_id int,
	CONSTRAINT fk_agent FOREIGN KEY (agent_id) REFERENCES agents(id)
);

-- table for quotes

