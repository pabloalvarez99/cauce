//! Raw C interface for the page's worker: no generated glue, no dependencies.
//! One `Run` per worker; the page drops the worker to free it.
#![allow(unsafe_code)]

use crate::{Run, Series};
use cauce_shallow::{Edge, Edges};

/// Room for `len` heights, to be filled by the caller and passed to [`cauce_new`].
#[unsafe(no_mangle)]
pub extern "C" fn cauce_buffer(len: usize) -> *mut f64 {
    Box::leak(vec![0.0; len].into_boxed_slice()).as_mut_ptr()
}

/// `open` has one bit per open edge: north 1, south 2, west 4, east 8.
/// Returns null if the solver rejects the grid.
///
/// # Safety
/// `bed` must come from `cauce_buffer(nx * ny)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_new(
    nx: usize,
    ny: usize,
    dx: f64,
    bed: *const f64,
    open: u32,
    manning: f64,
    factor: f64,
) -> *mut Run {
    let edge = |bit: u32| {
        if open & bit == 0 {
            Edge::Wall
        } else {
            Edge::Open
        }
    };
    let edges = Edges {
        north: edge(1),
        south: edge(2),
        west: edge(4),
        east: edge(8),
    };
    // SAFETY: the caller's contract above.
    let bed = unsafe { std::slice::from_raw_parts(bed, nx * ny) };
    match Run::new(nx, ny, dx, bed, edges, manning) {
        Ok(mut run) => {
            run.factor = factor;
            Box::into_raw(Box::new(run))
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// Starts from still water of these depths instead of dry ground. False if refused.
///
/// # Safety
/// `run` must come from `cauce_new` and `depth` from `cauce_buffer(nx * ny)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_fill(run: *mut Run, depth: *const f64) -> bool {
    // SAFETY: the caller's contract above.
    let run = unsafe { &mut *run };
    let grid = run.solver.grid();
    // SAFETY: the caller's contract above.
    let depth = unsafe { std::slice::from_raw_parts(depth, grid.nx * grid.ny) };
    run.solver.set_depth(depth).is_ok()
}

/// # Safety
/// `run` must come from `cauce_new`; the same holds for every function below.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_rain(run: *mut Run, t: f64, mm_h: f64) {
    // SAFETY: the caller's contract above.
    unsafe { &mut *run }.rain.push(t, mm_h);
}

/// Adds an empty inflow at `cell`; `cauce_inflow_point` fills the last one added.
///
/// # Safety
/// See `cauce_rain`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_inflow(run: *mut Run, cell: usize) {
    // SAFETY: the caller's contract above.
    unsafe { &mut *run }.inflows.push((cell, Series::default()));
}

/// # Safety
/// See `cauce_rain`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_inflow_point(run: *mut Run, t: f64, m3_s: f64) {
    // SAFETY: the caller's contract above.
    if let Some((_, series)) = unsafe { &mut *run }.inflows.last_mut() {
        series.push(t, m3_s);
    }
}

/// Runs to `t` and returns the `nx * ny` depths, valid until the next call. Traps,
/// which the page sees as an exception, if the water no longer adds up.
///
/// # Safety
/// See `cauce_rain`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cauce_advance(run: *mut Run, t: f64) -> *const f64 {
    // SAFETY: the caller's contract above.
    let run = unsafe { &mut *run };
    if let Err(error) = run.advance_to(t) {
        panic!("{error}");
    }
    run.solver.depth().as_ptr()
}
