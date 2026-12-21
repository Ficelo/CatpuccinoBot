import { agent } from "../models/agentsModel";
import { pool } from "../pool";

export async function getAllAgents() {
  const result = await pool.query("SELECT * FROM agents ORDER BY id");
  return result.rows;
}

export async function getAgentById(id: number) {
  const result = await pool.query("SELECT * FROM agents WHERE id = $1", [id]);
  return result.rows[0];
}

export async function createAgent(newAgent: agent) {
  const result = await pool.query("INSERT INTO agents (name) VALUES ($1) RETURNING *", [newAgent.name]);
  return result.rows[0];
}

export async function updateAgent(id: number, updatedAgent: agent) {
  const result = await pool.query("UPDATE agents SET name = $1 WHERE id = $2 RETURNING *", [updatedAgent.name, id]);
  return result.rows[0];
}

export async function deleteAgent(id: number) {
  const result = await pool.query("DELETE FROM agents WHERE id = $1", [id]);
  return result.rowCount !== null && result.rowCount > 0;
}