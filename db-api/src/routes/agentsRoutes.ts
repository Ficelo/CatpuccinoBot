import { Router } from "express";
import {
  createAgent,
  deleteAgent,
  getAgentById,
  getAllAgents,
  updateAgent,
} from "../controllers/agentsController";
import { agent } from "../models/agentsModel";
import { parseId } from "../utils/routeUtils";

const router = Router();

router.get("/", async (_req, res) => {
  return res.json(await getAllAgents());
});

router.get("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const found = await getAgentById(id);
  if (!found) return res.status(404).json({ error: "Agent not found", id });
  return res.json(found);
});

router.post("/", async (req, res) => {
  return res.status(201).json(await createAgent(req.body as agent));
});

router.put("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const updated = await updateAgent(id, req.body as agent);
  if (!updated) return res.status(404).json({ error: "Agent not found", id });
  return res.json(updated);
});

router.delete("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });
  if (!(await deleteAgent(id))) return res.status(404).json({ error: "Agent not found", id });
  return res.status(204).end();
});

export default router;