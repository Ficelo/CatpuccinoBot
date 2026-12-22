import { readdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pool } from "./pool";

const migrationsDirectory = fileURLToPath(new URL("../migrations/", import.meta.url));
const migrationPattern = /^\d+_[a-z0-9_-]+\.up\.sql$/;

async function migrationFiles() {
  return (await readdir(migrationsDirectory))
    .filter((file) => migrationPattern.test(file))
    .sort();
}

async function ensureMigrationTable() {
  await pool.query(`
    CREATE TABLE IF NOT EXISTS schema_migrations (
      name VARCHAR(255) PRIMARY KEY,
      applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )
  `);
}

async function runUp() {
  await ensureMigrationTable();
  const client = await pool.connect();
  try {
    await client.query("SELECT pg_advisory_lock($1, $2)", [178420, 1]);
    const files = await migrationFiles();
    const appliedResult = await client.query<{ name: string }>("SELECT name FROM schema_migrations");
    const applied = new Set(appliedResult.rows.map((row) => row.name));

    for (const file of files) {
      if (applied.has(file)) continue;

      const sql = await readFile(path.join(migrationsDirectory, file), "utf8");
      await client.query("BEGIN");
      try {
        await client.query(sql);
        await client.query("INSERT INTO schema_migrations (name) VALUES ($1)", [file]);
        await client.query("COMMIT");
        console.info(`Applied ${file}`);
      } catch (error) {
        await client.query("ROLLBACK");
        throw error;
      }
    }
  } finally {
    await client.query("SELECT pg_advisory_unlock($1, $2)", [178420, 1]);
    client.release();
  }
}

async function runDown() {
  await ensureMigrationTable();
  const client = await pool.connect();
  try {
    await client.query("SELECT pg_advisory_lock($1, $2)", [178420, 1]);
    const result = await client.query<{ name: string }>(
      "SELECT name FROM schema_migrations ORDER BY name DESC LIMIT 1"
    );
    const latest = result.rows[0]?.name;
    if (!latest) {
      console.info("No migrations to roll back");
      return;
    }

    const downFile = latest.replace(/\.up\.sql$/, ".down.sql");
    let sql: string;
    try {
      sql = await readFile(path.join(migrationsDirectory, downFile), "utf8");
    } catch {
      throw new Error(`Missing rollback file ${downFile}; refusing to alter the database`);
    }

    await client.query("BEGIN");
    try {
      await client.query(sql);
      await client.query("DELETE FROM schema_migrations WHERE name = $1", [latest]);
      await client.query("COMMIT");
      console.info(`Rolled back ${latest}`);
    } catch (error) {
      await client.query("ROLLBACK");
      throw error;
    }
  } finally {
    await client.query("SELECT pg_advisory_unlock($1, $2)", [178420, 1]);
    client.release();
  }
}

async function createMigration(rawName: string | undefined) {
  if (!rawName) throw new Error("Usage: npm run db:migration:create -- <name>");
  const slug = rawName.toLowerCase().trim().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  if (!slug) throw new Error("Migration name must include letters or numbers");

  const timestamp = new Date().toISOString().replace(/[-:TZ.]/g, "");
  const prefix = `${timestamp}_${slug}`;
  const upFile = path.join(migrationsDirectory, `${prefix}.up.sql`);
  const downFile = path.join(migrationsDirectory, `${prefix}.down.sql`);
  await writeFile(upFile, "-- Write the schema change in this file.\n", { flag: "wx" });
  await writeFile(downFile, "-- Write the rollback for the schema change in this file.\n", { flag: "wx" });
  console.info(`Created ${path.basename(upFile)} and ${path.basename(downFile)}`);
}

async function main() {
  const command = process.argv[2];
  if (command === "create") {
    await createMigration(process.argv.slice(3).join(" "));
    return;
  }
  if (command === "up") {
    await runUp();
    return;
  }
  if (command === "down") {
    await runDown();
    return;
  }
  throw new Error("Usage: migrations.ts <create|up|down> [migration-name]");
}

main()
  .catch((error: unknown) => {
    console.error(error);
    process.exitCode = 1;
  })
  .finally(async () => {
    await pool.end();
  });
