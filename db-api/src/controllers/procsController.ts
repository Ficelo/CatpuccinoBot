import { proc } from "../models/procsModel";
import { pool } from "../pool";

export async function getAllProcs() {
  const result = await pool.query("SELECT * FROM procs ORDER BY id");
  return result.rows;
}

export async function getProcById(id: number) {
  const result = await pool.query("SELECT * FROM procs WHERE id = $1", [id]);
  return result.rows[0];
}

export async function createProc(newProc: proc) {
  const result = await pool.query(
    "INSERT INTO procs (person_id, message_id, agent_id) VALUES ($1, $2, $3) RETURNING *",
    [newProc.person_id, newProc.message_id, newProc.agent_id]
  );
  return result.rows[0];
}

export async function updateProc(id: number, updatedProc: proc) {
  const result = await pool.query(
    "UPDATE procs SET person_id = $1, message_id = $2, agent_id = $3 WHERE id = $4 RETURNING *",
    [updatedProc.person_id, updatedProc.message_id, updatedProc.agent_id, id]
  );
  return result.rows[0];
}

export async function deleteProc(id: number) {
  const result = await pool.query("DELETE FROM procs WHERE id = $1", [id]);
  return result.rowCount !== null && result.rowCount > 0;
}