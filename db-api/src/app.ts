import express from "express";
import personsRoutes from "./routes/personsRoutes";
import messagesRoutes from "./routes/messagesRoutes";
import agentsRoutes from "./routes/agentsRoutes";
import procsRoutes from "./routes/procsRoutes";
import cors from "cors";

const app = express();

app.use(express.json());
app.use(cors());

app.use("/persons", personsRoutes);
app.use("/messages", messagesRoutes);
app.use("/agents", agentsRoutes);
app.use("/procs", procsRoutes);

app.use((error: unknown, _req: express.Request, res: express.Response, _next: express.NextFunction) => {
  console.error(error);
  return res.status(500).json({ error: "Internal server error" });
});

export default app;
