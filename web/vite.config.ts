import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { defineConfig, type Plugin } from "vite";

/** Fills the service worker with every file of the build, so one visit is enough. */
function offline(): Plugin {
  const dist = join(import.meta.dirname, "dist");
  return {
    name: "offline",
    apply: "build",
    closeBundle() {
      const files = (readdirSync(dist, { recursive: true, withFileTypes: true }))
        .filter((f) => f.isFile())
        .map((f) => relative(dist, join(f.parentPath, f.name)))
        .filter((f) => f !== "sw.js")
        .sort();
      // The maps of the other regions are saved when their region is picked (public/sw.js).
      const first = files.filter((f) => !/^towns[\\/](antofagasta|coquimbo)[\\/]/.test(f));
      const hash = createHash("sha256");
      for (const f of files) hash.update(f).update(readFileSync(join(dist, f)));
      const sw = join(dist, "sw.js");
      writeFileSync(
        sw,
        readFileSync(sw, "utf8")
          .replace("__VERSION__", `cauce-${hash.digest("hex").slice(0, 12)}`)
          .replace("__FILES__", JSON.stringify(["./", ...first])),
      );
    },
  };
}

export default defineConfig({ base: "./", plugins: [offline()], worker: { format: "es" } });
