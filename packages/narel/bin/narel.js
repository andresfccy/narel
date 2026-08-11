#!/usr/bin/env node

import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const packageRoot = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const binaryName = process.platform === "win32" ? "narel.exe" : "narel";
const bundledBinary = path.join(packageRoot, "bin", `${process.platform}-${process.arch}`, binaryName);
const result = spawnSync(bundledBinary, process.argv.slice(2), { stdio: "inherit" });

if (result.error?.code === "ENOENT") {
  console.error("Narel native binary is not bundled yet. Build the Rust CLI directly during Cycle 0.");
  process.exit(2);
}
if (result.error) {
  console.error(result.error.message);
  process.exit(1);
}
process.exit(result.status ?? 1);

