import swaggerUi from "swagger-ui-express";
import swaggerJsdoc from "swagger-jsdoc";
import app from "./app";
import config from "./config";

const swaggerOptions = {
  swaggerDefinition: {
    openapi: "3.0.0",
    info: {
      title: "Catpuccino db API",
      version: "1.0.0",
    },
  },
  apis: ["./src/routes/*.ts"],
};

const swaggerDocs = swaggerJsdoc(swaggerOptions);
app.use("/api-docs", swaggerUi.serve, swaggerUi.setup(swaggerDocs));

app.listen(config.port, () => {
  console.log(`Server is running on port ${config.port}`);
});
