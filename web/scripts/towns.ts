// Packs each town map (data/towns/maps) into one compressed file next to the page.
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const from = join(import.meta.dirname, "../../data/towns/maps");
const to = join(import.meta.dirname, "../public/towns");
rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });
for (const slug of readdirSync(from)) {
  const grids = ["terrain.u16", "lines.u8", "blocks.u8", "official.u8"].map((f) => readFileSync(join(from, slug, f)));
  writeFileSync(join(to, `${slug}.bin.gz`), gzipSync(Buffer.concat(grids), { level: 9 }));
}
