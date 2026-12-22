import { person } from "../models/personsModel";
import { pool } from "../pool";

export async function getPersonById(id: number) {
  const result = await pool.query(
    "SELECT * FROM persons WHERE id = $1",
    [id]
  );
  return result.rows[0];
}

export async function getPersonByDiscordId(discord_name: string) {
  const result = await pool.query(
    "SELECT * FROM persons WHERE discord_name = $1",
    [discord_name]
  );
  return result.rows[0];
}

export async function getPersonByFFXIVInfo(person: person) {
  const result = await pool.query(
    "SELECT * FROM persons WHERE ffxiv_name = $1 AND ffxiv_surname = $2 AND ffxiv_server = $3",
    [
      person.ffxiv_name,
      person.ffxiv_surname,
      person.ffxiv_server
    ]
  );
  return result.rows[0];
}

export async function getAllPersons() {
  const result = await pool.query(
    "SELECT * FROM persons"
  );
  return result.rows;
}

export async function createPerson(newPerson: person) {
  const result = await pool.query(
    "INSERT INTO persons (discord_name, ffxiv_name, ffxiv_surname, ffxiv_server)"
    + " VALUES ($1, $2, $3, $4) RETURNING *",
    [
      newPerson.discord_name,
      newPerson.ffxiv_name,
      newPerson.ffxiv_surname,
      newPerson.ffxiv_server
    ]
  );
  return result.rows[0];
}

export async function updatePerson(id: number, updatedPerson: person) {
  const result = await pool.query(
    "UPDATE persons SET discord_name = $1, ffxiv_name = $2, ffxiv_surname = $3, ffxiv_server = $4 WHERE id = $5 RETURNING *",
    [
      updatedPerson.discord_name,
      updatedPerson.ffxiv_name,
      updatedPerson.ffxiv_surname,
      updatedPerson.ffxiv_server,
      id
    ]
  );
  return result.rows[0];
}

export async function deletePerson(id: number) {
  const result = await pool.query("DELETE FROM persons WHERE id = $1", [id]);
  return result.rowCount !== null && result.rowCount > 0;
}

