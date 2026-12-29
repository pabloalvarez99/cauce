//! Two-dimensional shallow water solver.
//!
//! Finite volumes on a uniform grid: HLLC fluxes, the hydrostatic reconstruction of
//! Chen and Noelle (2017), MUSCL slopes, Heun time stepping and implicit Manning friction.
//!
//! The hydrostatic reconstruction of Audusse et al. (2004) is not used because it loses
//! the driving force of thin sheets on steep ground, which is how ravines wake up.

mod flux;
mod math;
mod solver;

pub use math::cbrt;
pub use solver::{Budget, Edge, Edges, Error, Grid, Params, Solver};
