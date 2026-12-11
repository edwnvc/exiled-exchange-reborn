// Same as pathofexile-dat's CLI (run.js) minus its sprite step: that step always reads PoE1 sprite
// lists (Art/UIDivinationImages.txt), which PoE2 dropped in the Dec 2026 patch, and crashed the export.
// Run from data/vendor: npx --yes -p pathofexile-dat@16.1.0 node ../../export-game.mjs
import { existsSync } from "node:fs";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { pathToFileURL } from "node:url";

// shortcut: the package doesn't export its CLI modules, so find npx's install through PATH; drop this script once upstream skips missing sprite lists
const pkg = process.env.PATH.split(path.delimiter)
  .map((dir) => path.join(dir, "..", "pathofexile-dat"))
  .find((dir) => existsSync(path.join(dir, "package.json")));
if (!pkg) throw new Error("pathofexile-dat not found; run through npx -p pathofexile-dat");
const cli = (name) => import(pathToFileURL(path.join(pkg, "dist", "cli", name)).href);
const loaders = await cli("bundle-loaders.js");
const { exportTables } = await cli("export-tables.js");

const config = JSON.parse(await fs.readFile("config.json", "utf-8"));
if (!config.steam) throw new Error('config.json needs "steam"');
console.log("Loading bundles index...");
const loader = await loaders.FileLoader.create(
  new loaders.CachingBundleLoader(new loaders.SteamBundleLoader(config.steam)),
);

const outDir = path.resolve("files");
await fs.rm(outDir, { recursive: true, force: true });
await fs.mkdir(outDir, { recursive: true });
for (const file of config.files) {
  // sprites and .dds need the upstream image step this script skips
  if (file.endsWith(".dds") || file.startsWith("Art/")) throw new Error(`unsupported export: ${file}`);
  await fs.writeFile(path.join(outDir, file.replace(/\//g, "@")), await loader.getFileContents(file));
}
await exportTables(config, path.resolve("tables"), loader);
