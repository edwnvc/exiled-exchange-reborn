// Lists every table/column in data/vendor/config.json that the current PoE2 dat schema
// no longer has, so all renames can be fixed in one pass before pathofexile-dat runs.
// Usage: node check-schema.mjs   (exit code 1 when something is missing)
import { readFileSync } from "node:fs";

const SCHEMA_URL =
  "https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json";
const POE2 = 2; // validFor bit flag

const config = JSON.parse(
  readFileSync(new URL("./data/vendor/config.json", import.meta.url), "utf8"),
);
const res = await fetch(SCHEMA_URL);
if (!res.ok) throw new Error(`schema download failed: ${res.status}`);
const schema = await res.json();

let problems = 0;
for (const table of config.tables) {
  const st = schema.tables.find(
    (t) => t.name === table.name && t.validFor & POE2,
  );
  if (!st) {
    console.log(`MISSING TABLE ${table.name}`);
    problems++;
    continue;
  }
  const have = new Set(st.columns.map((c) => c.name).filter(Boolean));
  const missing = table.columns.filter((c) => !have.has(c));
  if (missing.length) {
    problems++;
    console.log(`${table.name}: missing ${missing.join(", ")}`);
    console.log(`   available: ${[...have].join(", ")}`);
  }
}
console.log(problems ? `${problems} table(s) need fixing in config.json` : "schema OK");
process.exit(problems ? 1 : 0);
