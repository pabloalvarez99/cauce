# Security and Safety Policy

**If water or mud is coming: move away now from rivers, streams and ravines, and from streets where water or mud is coming down, without crossing them. If you cannot get away, go up now, onto something solid. Do not wait for it to cut your way.**

**Si viene agua o barro: aléjate ya de ríos, esteros y quebradas, y de las calles por donde baje agua o barro, sin cruzarlos. Si no puedes alejarte, sube ya a algo firme. No esperes a que te corte el paso.**

**In an emergency, call: 131 ambulance, 132 fire brigade (Bomberos), 133 police (Carabineros).** Do not wait for an answer from this project.

**Ante una emergencia, llama: 131 ambulancia, 132 Bomberos, 133 Carabineros.** No esperes una respuesta de este proyecto.

## Supported versions

`cauce` is a static web page and a workspace of Rust crates with no backend
server, user accounts, or database. Security and safety fixes apply to `main`
and to the latest published static build.

## Reporting a software vulnerability

Please do **not** open a public issue for an exploitable software vulnerability
(such as cross-site scripting, unsafe binary or JSON parsing in Rust or
WebAssembly, service-worker cache poisoning, or supply-chain flaws in build
scripts).

Report it privately using GitHub's **Security → Report a vulnerability** form on
this repository:

- <https://github.com/pabloalvarez99/cauce/security/advisories/new>

It reaches the maintainers privately, and anyone they add to the report. No email addresses are used. Include:

1. Affected files or components (`crates/`, `web/`, `scripts/`).
2. Minimal input or steps that reproduce the issue.
3. Expected impact on a person opening the page or running the tools.

## Reporting dangerous, misleading, or outdated safety advice

Because `cauce` touches ravines, rivers, mudflows, evacuation and emergency numbers,
**wrong, ambiguous, or overconfident guidance on screen can harm people
directly** and is treated with the same priority as a security vulnerability:

- **Public warning (recommended when safe to share):** open an issue using the
  **Wrong or dangerous advice** template so visitors and contributors can see
  the warning right away.
- **Private report:** if you prefer to report privately first, submit it through
  **Security → Report a vulnerability** (<https://github.com/pabloalvarez99/cauce/security/advisories/new>).
  It reaches the maintainers privately, and anyone they add to the report.

Please include:

- The exact text, number, or screen shown by `cauce` (and in which language or
  viewport).
- How a person could misread or act on it to their harm.
- The official source that governs the topic (for Chile: SENAPRED at <https://senapred.cl/>).
