// Serves the built page on a free loopback port. Text is compressed as static hosts do;
// binary files are sent as they are. A link, if given, is shared by all requests and
// slows every one of them, workers and service worker included.
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import * as native from "node:path";
import { extname, type posix } from "node:path";
import { gzipSync } from "node:zlib";

const TYPES: Record<string, string> = {
  ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".wasm": "application/wasm",
};

/** The file a request asks for. A folder is asked for by the URL, whose slashes are not
 * the ones a path ends with on Windows. */
export function fileFor(root: string, url: string, paths: Pick<typeof posix, "join" | "normalize"> = native): string {
  const { pathname } = new URL(url, "http://x");
  return paths.join(root, paths.normalize(pathname.endsWith("/") ? `${pathname}index.html` : pathname));
}

export interface Link {
  latencyMs: number;
  bytesPerSecond: number;
}

export async function serve(root: string, link?: Link, missing?: RegExp): Promise<{ url: string; sent: () => number; files: () => [string, number][]; close: () => void }> {
  let sent = 0;
  const files: [string, number][] = [];
  let free = 0;
  const server = createServer(async (request, response) => {
    const file = fileFor(root, request.url!);
    try {
      if (missing?.test(request.url!)) throw new Error("left out");
      const type = TYPES[extname(file)] ?? "application/octet-stream";
      const compress = type !== "application/octet-stream";
      const raw = await readFile(file);
      // As GitHub Pages does: a file the browser already holds is confirmed, not sent again.
      const etag = `"${createHash("sha256").update(raw).digest("hex").slice(0, 16)}"`;
      const same = request.headers["if-none-match"] === etag;
      const body = same ? Buffer.alloc(0) : compress ? gzipSync(raw) : raw;
      if (link) {
        const now = Date.now();
        free = Math.max(free, now + link.latencyMs) + (1000 * body.length) / link.bytesPerSecond;
        await new Promise((r) => setTimeout(r, free - now));
      }
      sent += body.length;
      files.push([request.url!, body.length]);
      response.writeHead(same ? 304 : 200, {
        "content-type": type,
        etag,
        ...(compress && !same && { "content-encoding": "gzip" }),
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
    files: () => files,
    close: () => {
      server.closeAllConnections();
      server.close();
    },
  };
}
