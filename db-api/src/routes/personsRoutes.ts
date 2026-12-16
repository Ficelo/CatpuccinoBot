import { Router } from "express";
import { createPerson, getAllPersons, getPersonById } from "../controllers/personsController";
import { person } from "../models/personsModel";

const router = Router();

/**
 * @swagger
 * components:
 *  schemas:
 *    Person:
 *      type: object
 *      properties:
 *        id:
 *          type: string
 *        discord_name:
 *          type: string
 *        ffxiv_name:
 *          type: string
 *        ffxiv_surname:
 *          type: string
 *        ffxiv_server:
 *          type: string
 */

/**
 * @swagger
 * /persons:
 *    get:
 *      summary: Get all the persons
 *      responses:
 *        200:
 *          description: The persons
 *          content:
 *            application/json:
 *              schema:
 *                type: array
 *                $ref: '#components/schemas/Person'
 */
router.get("/", async (req, res) => {
  const persons = await getAllPersons();
  return res.json(persons);
});

/**
 * @swagger
 * /persons/{id}:
 *    get:
 *      summary: Get the info on a person in the server
 *      parameters:
 *          - in: path
 *            name: id
 *            required: true
 *            schema:
 *              type: number
 *      responses:
 *        200:
 *          description: The person
 *          content:
 *            application/json:
 *              schema:
 *                $ref: '#components/schemas/Person'
 *        404:
 *          description: Could not find person with this id
 */
router.get("/:id", async (req, res) => {
    const id = Number(req.params.id);
    const person = await getPersonById(id);

    if (!person) {
        return res
          .status(404)
          .json({error: "Could not find person with this id: ", id});
    }

    return res.json(person);
});

/**
 * @swagger
 * /persons:
 *  post:
 *    summary: Create a new person
 *    requestBody:
 *        required: true
 *        content:
 *          application/json:
 *            schema:
 *              $ref: '#components/schemas/Person'
 *    responses:
 *      201:
 *        description: The person is created
 *        content:
 *          application/json:
 *            schema:
 *              $ref: '#components/schemas/Person'
 *      500:
 *        description: Could not create the person
 *        content:
 *          application/json:
 */
router.post("/", async (req, res) => {
  console.log(req.body);
  const newPerson = req.body as person;
  const createdNewPerson = await createPerson(newPerson);

  if (!createdNewPerson) {
    return res
      .status(500)
      .json({error: "Person could not be created these parametes: ", newPerson});
  }

  return res.status(201).json(createdNewPerson);
});

export default router;
