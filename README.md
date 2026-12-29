# cauce

Which ravines and rivers wake up with the coming rain.

Early development. **Past events only; this is not a hazard warning.** In an
emergency follow [SENAPRED](https://senapred.cl/).

## What works

- `crates/shallow`: well-balanced finite volume shallow water solver, tested
  against exact solutions.
- A page that runs that solver in the browser: lift the gate of a dam on a
  100 m channel and compare with Ritter (dry bed) or Stoker (wet bed). The
  test `web/test/dam.test.ts` requires a mean depth difference under 1.5 %.
- A viewer for reconstructed events. Atacama, March 2015 (Chañaral) shows the
  relief and the satellite mud footprint; its water is computed only for the
  first hours.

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
