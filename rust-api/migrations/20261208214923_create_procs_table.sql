-- Add migration script here
CREATE TABLE procs (
	id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
	person_id int,
	CONSTRAINT fk_person FOREIGN KEY (person_id) REFERENCES persons(id),
	message_id int,
	CONSTRAINT fk_message FOREIGN KEY (message_id) REFERENCES messages(id),
	agent_id int,
	CONSTRAINT fk_agent FOREIGN KEY (agent_id) REFERENCES agents(id)
);