// Serves the built page on a free loopback port. Text is compressed as static hosts do;
// binary files are sent as they are. A link, if given, is shared by all requests and
// slows every one of them, workers and service worker included.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { gzipSync } from "node:zlib";

const TYPES: Record<string, string> = {
  ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".wasm": "application/wasm",
};

export interface Link {
  latencyMs: number;
  bytesPerSecond: number;
}

export async function serve(root: string, link?: Link): Promise<{ url: string; sent: () => number; close: () => void }> {
  let sent = 0;
  let free = 0;
  const server = createServer(async (request, response) => {
    const path = normalize(new URL(request.url!, "http://x").pathname);
    const file = join(root, path.endsWith("/") ? `${path}index.html` : path);
    try {
      const type = TYPES[extname(file)] ?? "application/octet-stream";
      const compress = type !== "application/octet-stream";
      const raw = await readFile(file);
      const body = compress ? gzipSync(raw) : raw;
      if (link) {
        const now = Date.now();
        free = Math.max(free, now + link.latencyMs) + (1000 * body.length) / link.bytesPerSecond;
        await new Promise((r) => setTimeout(r, free - now));
      }
      sent += body.length;
      response.writeHead(200, {
        "content-type": type,
        ...(compress && { "content-encoding": "gzip" }),
        "content-length": body.length,
        "cache-control": "max-age=600",
      });
      response.end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
  const { port } = server.address() as { port: number };
  return {
    url: `http://127.0.0.1:${port}/`,
    sent: () => sent,
    close: () => {
      server.closeAllConnections();
      server.close();
    },
  };
}
