import { Router } from "express";
import {
  createProc,
  deleteProc,
  getAllProcs,
  getProcById,
  updateProc,
} from "../controllers/procsController";
import { proc } from "../models/procsModel";
import { parseId } from "../utils/routeUtils";

const router = Router();

router.get("/", async (_req, res) => {
  return res.json(await getAllProcs());
});

router.get("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const found = await getProcById(id);
  if (!found) return res.status(404).json({ error: "Proc not found", id });
  return res.json(found);
});

router.post("/", async (req, res) => {
  return res.status(201).json(await createProc(req.body as proc));
});

router.put("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });

  const updated = await updateProc(id, req.body as proc);
  if (!updated) return res.status(404).json({ error: "Proc not found", id });
  return res.json(updated);
});

router.delete("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) return res.status(400).json({ error: "id must be a positive integer" });
  if (!(await deleteProc(id))) return res.status(404).json({ error: "Proc not found", id });
  return res.status(204).end();
});

export default router;