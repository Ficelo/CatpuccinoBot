import express from "express";
import personsRoutes from "./routes/personsRoutes";
import cors from "cors";

const app = express();

app.use(express.json());
app.use(cors());

app.use("/persons", personsRoutes);

export default app;
