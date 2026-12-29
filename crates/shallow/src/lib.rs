//! Two-dimensional shallow water solver.
//!
//! Finite volumes on a uniform grid: HLLC fluxes, the hydrostatic reconstruction of
//! Chen and Noelle (2017), MUSCL slopes, Heun time stepping and implicit Manning friction.
//!
//! The hydrostatic reconstruction of Audusse et al. (2004) is not used because it loses
//! the driving force of thin sheets on steep ground, which is how ravines wake up.

mod band;
mod flux;
mod math;
mod solver;

pub use math::cbrt;
pub use solver::{Budget, Edge, Edges, Error, Grid, Params, Solver};

/// Revision of the numerics, written next to computed results so that old ones can be
/// told apart. It goes up with any change that alters a bit of a result; the test
/// `tests/engine.rs` fails until it does.
///
/// 2: no second-order slopes where the ground steps more than the depth, which had
/// left thin water stuck on steep hillsides.
/// 3: a step that would overdraw a cell is taken again with half the length; 2 set
/// the negative depth to zero, which created water.
pub const ENGINE: u32 = 3;
