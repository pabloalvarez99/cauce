# cauce

Which ravines and rivers wake up with the coming rain.

Early development. **Past events only; this is not a hazard warning.** In an
emergency follow [SENAPRED](https://senapred.cl/).

## The test it failed

**The computation fell four times short, so it is no good for deciding anything
on large rivers.** For the Mataquito at Licantén, June 2023, with everything set
on another flood (Atacama 2015), it gives 1,241 m³/s. The gauge recorded at
least 5,300 m³/s before it failed. Nothing was adjusted to close the gap; why it
happens: mostly a runoff coefficient taken from a desert, which does not explain
all of it. See [LICANTEN.md](LICANTEN.md).

Until that is understood, no danger level is computed from rain.

## What works

- `crates/shallow`: well-balanced finite volume shallow water solver, tested
  against exact solutions.
- A page that runs that solver in the browser: lift the gate of a dam on a
  100 m channel and compare with Ritter (dry bed) or Stoker (wet bed). The
  test `web/test/dam.test.ts` requires a mean depth difference under 1.5 %.
- A viewer for reconstructed events. Atacama, March 2015 (Chañaral) shows the
  relief and the satellite mud footprint; its water is being recomputed.

## Run

Needs Rust with the `wasm32-unknown-unknown` target and Node 22.

```sh
cd web
npm ci
npm run dev   # http://127.0.0.1:5173
```

`./ci.sh` runs every check. How runs are scored against satellite footprints,
and the simple method they have to beat, is fixed in [SCORING.md](SCORING.md).
 Data origins and licences are in [DATA.md](DATA.md).

## License

MIT
