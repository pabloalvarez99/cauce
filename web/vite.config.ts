import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { defineConfig, type Plugin } from "vite";
import { fill } from "./src/channel.ts";
import { strings } from "./src/i18n.ts";

/** Writes into the page what protects the reader, in Spanish, so that it is there before the
 * script arrives, or if it never does. The script then writes the same again, or in English. */
function written(): Plugin {
  const s = strings.es as Record<string, string>;
  const escape = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
  const numbers = readFileSync(join(import.meta.dirname, "../data/emergency.csv"), "utf8")
    .trim().split(/\r?\n/).slice(1)
    .map((row) => ({ number: row.split(",")[0]!, consulted: row.split(",").at(-1)! }));
  const date = numbers[0]!.consulted.split("-").reverse().join("-");
  const call = (number: string, text: string) => `<a href="tel:${number}">${escape(text)}</a>`;
  const todo = () => readFileSync(join(import.meta.dirname, "src/todo.html"), "utf8").trimEnd();
  const en = strings.en as Record<string, string>;
  const known = () => readFileSync(join(import.meta.dirname, "src/known.html"), "utf8").trimEnd();
  const inEnglish = (html: string) =>
    html.replace(/ data-t="(\w+)"([^<>]*)><\//g, (_, key, after) => `${after}>${escape(en[key]!)}</`);
  const signsEn = () =>
    `<div id="signs-en" class="until-script" lang="en" tabindex="-1" data-again="signs"><h3>${escape(en.signsTitle!)}</h3><ul>${[1, 2, 3, 4, 5].map((n) => `<li>${escape(en[`sign${n}`]!)}</li>`).join("")}</ul><p class="reading">${escape(en.floodNight!)}</p></div>`;
  // Until the script fills that part: empty must not read as nothing there.
  const notLoaded = `<p class="reading not-loaded"><span>${escape(s.notLoaded!)}</span> <span lang="en">${escape(en.notLoaded!)}</span></p>`;
  return {
    name: "written",
    transformIndexHtml: (html) =>
      html
        // What to do is written once (src/todo.html) and put the same on every place that says it.
        .replaceAll("<!--todo-->", todo)
        // The same in English, for before the script takes over (src/main.ts, takeOver): on a
        // bad signal the module may not arrive, and then <noscript> shows nothing either.
        .replaceAll("<!--not-loaded-->", () => notLoaded)
        .replace("<!--signs-en-->", signsEn)
        .replace("<!--todo-en-->", () => `<div id="do-en" class="until-script" lang="en" tabindex="-1" data-again="do">${inEnglish(todo())}<p><a href="#signs-en">${escape(en.toSigns!)}</a></p>${inEnglish(known())}</div>`)
        .replace("<!--known-->", known)
        .replace(/<(\w+)([^<>]*?) data-t="(\w+)"([^<>]*)><\/\1>/g, (_, tag, before, key, after) => {
          if (!(key in s)) throw new Error(`index.html: no string "${key}"`);
          return `<${tag}${before} data-t="${key}"${after}>${escape(s[key]!)}</${tag}>`;
        })
        .replace('<p id="sos"></p>', () =>
          `<p id="sos"><span>${escape(fill(s.sos!, { date }))}</span>${numbers.map(({ number }) => call(number, `${number} ${s[`s${number}`]}`)).join("")}<span>${escape(s.sosFail!)}</span></p>`)
        .replace('<ul id="numbers"></ul>', () =>
          `<ul id="numbers">${numbers.map(({ number }) => `<li>${call(number, `${number} · ${s[`n${number}`]}`)}</li>`).join("")}</ul>`),
  };
}

/** Puts the stylesheet in the page: on a slow link a second request holds the first screen. */
function inlined(): Plugin {
  return {
    name: "inlined",
    apply: "build",
    enforce: "post",
    generateBundle(_, bundle) {
      const page = bundle["index.html"];
      if (page?.type !== "asset") throw new Error("inlined: no index.html");
      let html = String(page.source);
      for (const [name, file] of Object.entries(bundle)) {
        if (file.type !== "asset" || !name.endsWith(".css")) continue;
        const link = new RegExp(`<link rel="stylesheet"[^>]*href="\\./${name}">`);
        if (!link.test(html)) throw new Error(`inlined: index.html does not link ${name}`);
        html = html.replace(link, () => `<style>${String(file.source)}</style>`);
        delete bundle[name];
      }
      page.source = html;
    },
  };
}

/** Fills the service worker with every file of the build, so one visit is enough. */
function offline(): Plugin {
  const dist = join(import.meta.dirname, "dist");
  return {
    name: "offline",
    apply: "build",
    closeBundle() {
      const files = (readdirSync(dist, { recursive: true, withFileTypes: true }))
        .filter((f) => f.isFile())
        .map((f) => relative(dist, join(f.parentPath, f.name)).replaceAll("\\", "/"))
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

export default defineConfig({ base: "./", plugins: [written(), inlined(), offline()], worker: { format: "es" } });
