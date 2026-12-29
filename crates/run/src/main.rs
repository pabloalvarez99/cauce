//! `cauce-run <scene dir> <out.raw> [--factor 1] [--film-mm off] [--threads N] [--frames 144]`

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use cauce_run::{FRAMES, Scene, write_frames};
    use std::{path::PathBuf, time::Instant};

    const USAGE: &str = "usage: cauce-run <scene dir> <out.raw> \
        [--factor F] [--film-mm MM] [--threads N] [--frames N]";
    let mut paths = Vec::new();
    let (mut factor, mut count, mut film) = (1.0, FRAMES, None);
    let mut threads = std::thread::available_parallelism()?.get().min(8);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(USAGE);
        match arg.as_str() {
            "--factor" => factor = value()?.parse()?,
            "--frames" => count = value()?.parse()?,
            "--film-mm" => film = Some(value()?.parse::<f64>()? / 1000.0),
            "--threads" => threads = value()?.parse()?,
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    let [dir, out] = paths.as_slice() else {
        return Err(USAGE.into());
    };
    let mut scene = Scene::load(dir, factor, film)?;
    scene.run.solver.set_threads(threads)?;
    let cells = scene.cells;
    let start = Instant::now();
    write_frames(&mut scene, out, count, |i, run, classes| {
        let visible = classes.iter().filter(|&&c| c > 0).count();
        eprintln!(
            "{i}/{count} t {:.1} h wall {:.1} s steps {} computed {:.0} % visible {:.1} % volume error {:.1e} m3, steps redone {}",
            run.solver.time() / 3600.0,
            start.elapsed().as_secs_f64(),
            run.solver.steps(),
            100.0 * run.solver.active_share(),
            100.0 * visible as f64 / cells as f64,
            run.solver.budget().error(),
            run.solver.rejected_steps(),
        );
    })?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
