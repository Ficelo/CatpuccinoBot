import dotenv from "dotenv";

dotenv.config();

interface Config {
  port: Number,
  nodeEnv: String
}

const config : Config = {
  port: Number(process.env.port) || 5000,
  nodeEnv: process.env.nodeEnv || "developement"
};

console.info("Test env port", config.port);

export default config;
