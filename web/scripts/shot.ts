// Screenshots through the DevTools protocol, software rendering only.
// node scripts/shot.ts <url> <out.png> <width> <height> [light|dark] [wait_ms] [script] [after_ms]
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [url, out, width = "390", height = "844", scheme = "light", wait = "4000", script, after = "1500"] = process.argv.slice(2);
const profile = mkdtempSync(join(tmpdir(), "cauce-shot-"));
const chrome = spawn("chromium", [
  "--headless=new", "--disable-gpu", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank",
]);
const endpoint = await new Promise<string>((resolve) => {
  chrome.stderr.on("data", (d) => {
    const m = String(d).match(/ws:\/\/\S+/);
    if (m) resolve(m[0]);
  });
});
const port = new URL(endpoint).port;
const pages = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()) as { type: string; webSocketDebuggerUrl: string }[];
const socket = new WebSocket(pages.find((p) => p.type === "page")!.webSocketDebuggerUrl);
await new Promise((r) => socket.addEventListener("open", r));
let id = 0;
const waiting = new Map<number, (v: any) => void>();
socket.addEventListener("message", (e) => {
  const m = JSON.parse(String(e.data));
  waiting.get(m.id)?.(m.result);
  if ((m.method === "Runtime.consoleAPICalled" && m.params.type !== "debug") || m.method === "Runtime.exceptionThrown") {
    console.log(JSON.stringify(m.params).slice(0, 400));
  }
});
const send = (method: string, params: object = {}) =>
  new Promise<any>((resolve) => {
    waiting.set(++id, resolve);
    socket.send(JSON.stringify({ id, method, params }));
  });
await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: +width, height: +height, deviceScaleFactor: 1, mobile: +width < 600 });
await send("Emulation.setEmulatedMedia", {
  features: [{ name: "prefers-color-scheme", value: scheme }, { name: "prefers-reduced-motion", value: process.env.MOTION ?? "reduce" }],
});
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, +wait));
if (script) {
  await send("Runtime.evaluate", { expression: script });
  await new Promise((r) => setTimeout(r, +after));
}
const shot = await send("Page.captureScreenshot", { captureBeyondViewport: true });
writeFileSync(out!, Buffer.from(shot.data, "base64"));
chrome.kill();
await new Promise((r) => chrome.on("exit", r));
// Chromium helpers can outlive the browser and still be writing here.
try {
  rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
} catch {}
process.exit(0);
