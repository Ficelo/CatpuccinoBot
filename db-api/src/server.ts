import { readFileSync } from "node:fs";
import swaggerUi from "swagger-ui-express";
import { parse } from "yaml";
import app from "./app";
import config from "./config";

const swaggerDocs = parse(readFileSync(new URL("../openapi.yaml", import.meta.url), "utf8"));
app.use("/api-docs", swaggerUi.serve, swaggerUi.setup(swaggerDocs));

app.listen(config.port, () => {
  console.log(`Server is running on port ${config.port}`);
});
