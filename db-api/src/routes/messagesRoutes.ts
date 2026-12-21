import { Router } from "express";
import {
  createMessage,
  deleteMessage,
  getAllMessages,
  getMessageById,
  updateMessage,
} from "../controllers/messagesController";
import { message } from "../models/messagesModel";
import { parseId } from "../utils/routeUtils";

const router = Router();

router.get("/", async (_req, res) => {
  return res.json(await getAllMessages());
});

router.get("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const found = await getMessageById(id);
  if (!found) return res.status(404).json({ error: "Message not found", id });
  return res.json(found);
});

router.post("/", async (req, res) => {
  return res.status(201).json(await createMessage(req.body as message));
});

router.put("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const updated = await updateMessage(id, req.body as message);
  if (!updated) return res.status(404).json({ error: "Message not found", id });
  return res.json(updated);
});

router.delete("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });
  if (!(await deleteMessage(id))) return res.status(404).json({ error: "Message not found", id });
  return res.status(204).end();
});

export default router;