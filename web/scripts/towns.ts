// Packs each town map (data/towns/maps) into one compressed file next to the page.
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const data = join(import.meta.dirname, "../../data/towns");
const to = join(import.meta.dirname, "../public/towns");
rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });
for (const region of ["maps", "maps-antofagasta", "maps-coquimbo"]) {
  for (const slug of readdirSync(join(data, region))) {
    const file = (name: string) => join(data, region, slug, name);
    const grid = (name: string) => readFileSync(file(name));
    const blocks = grid("blocks.u8");
    // Antofagasta is published without computed lines (TOWNS.md).
    const lines = existsSync(file("lines.u8")) ? grid("lines.u8") : Buffer.alloc(blocks.length);
    writeFileSync(join(to, `${slug}.bin.gz`), gzipSync(Buffer.concat([grid("terrain.u16"), lines, blocks, grid("official.u8")]), { level: 9 }));
  }
}
