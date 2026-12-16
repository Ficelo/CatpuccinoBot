import { person } from "../models/personsModel";
import { pool } from "../pool";

export async function getPersonById(id: number) {
  const result = await pool.query(
    "SELECT * FROM persons WHERE id = $1",
    [id]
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

