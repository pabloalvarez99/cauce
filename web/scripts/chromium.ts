// A headless Chromium driven through the DevTools protocol, software rendering only.
import { spawn, type ChildProcess } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export interface Browser {
  send(method: string, params?: object): Promise<any>;
  on(listener: (method: string, params: any) => void): void;
  /** Value of an expression in the page, waiting for it if it is a promise. */
  evaluate<T>(expression: string): Promise<T>;
  close(): Promise<void>;
}

// Browsers are tied to this process: however it ends, the process group opened here goes with it.
// Nothing is looked for by name. SIGKILL of this process cannot be covered: nothing runs then.
const running = new Set<() => void>();
// Windows has no process groups to signal: only the browser itself is killed there.
const grouped = process.platform !== "win32";
const sweep = () => running.forEach((end) => end());
process.on("exit", sweep);
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) {
  process.once(signal, () => {
    sweep();
    process.kill(process.pid, signal);
  });
}
function killGroup(child: ChildProcess) {
  try {
    if (grouped) process.kill(-child.pid!, "SIGKILL");
    else child.kill("SIGKILL");
  } catch {} // Already gone.
}

export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export async function launch({ blockStorage = false } = {}): Promise<Browser> {
  const profile = mkdtempSync(join(tmpdir(), "cauce-chromium-"));
  if (blockStorage) {
    // What a person sets as «block all cookies»: no local storage, caches or workers.
    mkdirSync(join(profile, "Default"));
    writeFileSync(join(profile, "Default/Preferences"), JSON.stringify({ profile: { default_content_setting_values: { cookies: 2 } } }));
  }
  const chrome = spawn(process.env.CHROMIUM ?? "chromium", [
    "--headless=new", "--disable-gpu", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank",
  ], { detached: grouped });
  const end = () => {
    killGroup(chrome);
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    } catch {}
  };
  running.add(end);
  chrome.once("exit", () => {
    end();
    running.delete(end);
  });
  const endpoint = await new Promise<string>((resolve, reject) => {
    chrome.on("error", reject);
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
  const waiting = new Map<number, { resolve: (v: any) => void; reject: (e: Error) => void }>();
  const listeners: ((method: string, params: any) => void)[] = [];
  socket.addEventListener("message", (e) => {
    const m = JSON.parse(String(e.data));
    if (m.id === undefined) return listeners.forEach((f) => f(m.method, m.params));
    const call = waiting.get(m.id);
    waiting.delete(m.id);
    if (m.error) call?.reject(new Error(m.error.message));
    else call?.resolve(m.result);
  });
  const send = (method: string, params: object = {}) =>
    new Promise<any>((resolve, reject) => {
      waiting.set(++id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });
  await send("Runtime.enable");
  return {
    send,
    on: (listener) => listeners.push(listener),
    async evaluate<T>(expression: string) {
      const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? "evaluate failed");
      return r.result.value as T;
    },
    async close() {
      socket.close();
      chrome.kill();
      await new Promise((r) => chrome.on("exit", r));
    },
  };
}
