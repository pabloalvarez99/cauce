// Builds the solver and puts it where the worker imports it from.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "../..");
execFileSync(
  "cargo",
  ["build", "--locked", "--release", "-p", "cauce-bindings", "--target", "wasm32-unknown-unknown"],
  { cwd: root, stdio: "inherit" },
);
copyFileSync(
  join(root, "target/wasm32-unknown-unknown/release/cauce_bindings.wasm"),
  join(root, "web/src/cauce.wasm"),
);
