// Screenshots of the page.
// node scripts/shot.ts <url> <out.png> <width> <height> [light|dark] [wait_ms] [script] [after_ms]
import { writeFileSync } from "node:fs";
import { launch, sleep } from "./chromium.ts";

const [url, out, width = "390", height = "844", scheme = "light", wait = "4000", script, after = "1500"] = process.argv.slice(2);
const browser = await launch();
browser.on((method, params) => {
  if ((method === "Runtime.consoleAPICalled" && params.type !== "debug") || method === "Runtime.exceptionThrown") {
    console.log(JSON.stringify(params).slice(0, 400));
  }
});
await browser.send("Emulation.setDeviceMetricsOverride", { width: +width, height: +height, deviceScaleFactor: 1, mobile: +width < 600 });
await browser.send("Emulation.setEmulatedMedia", {
  features: [{ name: "prefers-color-scheme", value: scheme }, { name: "prefers-reduced-motion", value: process.env.MOTION ?? "reduce" }],
});
await browser.send("Page.navigate", { url });
await sleep(+wait);
if (script) {
  await browser.send("Runtime.evaluate", { expression: script });
  await sleep(+after);
}
const shot = await browser.send("Page.captureScreenshot", { captureBeyondViewport: true });
writeFileSync(out!, Buffer.from(shot.data, "base64"));
await browser.close();
process.exit(0);
