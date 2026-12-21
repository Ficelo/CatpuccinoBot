import { Router } from "express";
import { createPerson, deletePerson, getAllPersons, getPersonById, updatePerson } from "../controllers/personsController";
import { person } from "../models/personsModel";
import { parseId } from "../utils/routeUtils";

const router = Router();

router.get("/", async (req, res) => {
  const persons = await getAllPersons();
  return res.json(persons);
});

router.get("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) {
    return res.status(400).json({ error: "id must be a positive integer" });
  }
    const person = await getPersonById(id);

    if (!person) {
        return res
          .status(404)
          .json({error: "Could not find person with this id: ", id});
    }

    return res.json(person);
});

router.post("/", async (req, res) => {
  const newPerson = req.body as person;
  const createdNewPerson = await createPerson(newPerson);

  if (!createdNewPerson) {
    return res
      .status(500)
      .json({error: "Person could not be created these parametes: ", newPerson});
  }

  return res.status(201).json(createdNewPerson);
});

router.put("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) {
    return res.status(400).json({ error: "id must be a positive integer" });
  }

  const updated = await updatePerson(id, req.body as person);
  if (!updated) {
    return res.status(404).json({ error: "Could not find person with this id", id });
  }
  return res.json(updated);
});

router.delete("/:id", async (req, res) => {
  const id = parseId(req.params.id);
  if (id === null) {
    return res.status(400).json({ error: "id must be a positive integer" });
  }

  const deleted = await deletePerson(id);
  if (!deleted) {
    return res.status(404).json({ error: "Could not find person with this id", id });
  }
  return res.status(204).end();
});

export default router;
