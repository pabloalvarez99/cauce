// Builds the solver and puts it where the worker imports it from.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = join(import.meta.dirname, "../..");
// Cargo resolves a relative CARGO_TARGET_DIR against its working directory, here the root.
const target = resolve(root, process.env.CARGO_TARGET_DIR || "target");
execFileSync(
  "cargo",
  ["build", "--locked", "--release", "-p", "cauce-bindings", "--target", "wasm32-unknown-unknown"],
  { cwd: root, stdio: "inherit" },
);
copyFileSync(
  join(target, "wasm32-unknown-unknown/release/cauce_bindings.wasm"),
  join(root, "web/src/cauce.wasm"),
);
