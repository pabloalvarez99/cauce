# cauce

Which ravines and rivers wake up with the coming rain.

Early development. **Past events only; this is not a hazard warning.** In an
emergency follow [SENAPRED](https://senapred.cl/).

## What works

- `crates/shallow`: well-balanced finite volume shallow water solver, tested
  against exact solutions and a real steep hillside. Blocks far from any water
  are skipped and bands of blocks run on several threads; a test requires the
  same bits either way.
- `crates/run`: `cauce-run`, which computes an event's frames natively.
- A page that runs that solver in the browser: lift the gate of a dam on a
  100 m channel and compare with Ritter (dry bed) or Stoker (wet bed). The
  test `web/test/dam.test.ts` requires a mean depth difference under 1.5 %.
- A viewer for reconstructed events. Atacama, March 2015 (Chañaral) shows the
  relief and the satellite mud footprint; its water is being recomputed.

## Compute an event

```sh
cargo run --release -p cauce-run -- data/events/atacama-2015-chanaral target/frames.raw
```

The result is exact: every cell that can change is computed. While it rains on
the whole grid that means all of them. `--film-mm 1` holds water shallower than
1 mm where it is, so that most blocks can be skipped: about six times faster over
the first 4 h of the Chañaral scene, at the price of up to 5.6 % of the visible
cells changing class. It is off by default and not used for anything published.
Measure it with `scripts/compare_frames.py exact.raw film.raw 150000`.

## Keyboard, large text, slow phone

`web/test/browser/` runs the built page in headless Chromium: Tab reaches every
control, each control has a name and each slider a value in words, text at 200 %
fits a 320 px screen and keeps AA contrast. On a simulated 3G link (400 ms,
50 kB/s) with the main thread slowed six times it also requires the warning
within 5 s, the map within 20 s, under 700 kB, and a reload with the server
gone. It has not been tried with a real screen reader or on a real phone.

## Run

Needs Rust with the `wasm32-unknown-unknown` target and Node 22.

```sh
cd web
npm ci
npm run dev   # http://127.0.0.1:5173
```

`./ci.sh` runs every check. Data origins and licences are in [DATA.md](DATA.md).

## License

MIT
