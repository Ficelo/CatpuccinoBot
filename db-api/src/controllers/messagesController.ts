import { message } from "../models/messagesModel";
import { pool } from "../pool";

export async function getAllMessages() {
  const result = await pool.query("SELECT * FROM messages ORDER BY id");
  return result.rows;
}

export async function getMessageById(id: number) {
  const result = await pool.query("SELECT * FROM messages WHERE id = $1", [id]);
  return result.rows[0];
}

export async function createMessage(newMessage: message) {
  const result = await pool.query(
    "INSERT INTO messages (discord_name, text, attachment_link, messages_date) VALUES ($1, $2, $3, $4) RETURNING *",
    [newMessage.discord_name, newMessage.text, newMessage.attachment_link, newMessage.messages_date]
  );
  return result.rows[0];
}

export async function updateMessage(id: number, updatedMessage: message) {
  const result = await pool.query(
    "UPDATE messages SET discord_name = $1, text = $2, attachment_link = $3, messages_date = $4 WHERE id = $5 RETURNING *",
    [updatedMessage.discord_name, updatedMessage.text, updatedMessage.attachment_link, updatedMessage.messages_date, id]
  );
  return result.rows[0];
}

export async function deleteMessage(id: number) {
  const result = await pool.query("DELETE FROM messages WHERE id = $1", [id]);
  return result.rowCount !== null && result.rowCount > 0;
}