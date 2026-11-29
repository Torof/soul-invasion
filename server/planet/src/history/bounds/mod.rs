//! The plates' boundaries as objects (version 22, the lead's 29
//! November: a boundary is a consequence, born, living and dying for a
//! named cause, never guessed again at each step).
//!
//! **The seam** (the mixed period, from this version until every kind
//! of boundary is an object). One kind of boundary is an object so far:
//!
//! - **the trench** ([`trench`]): a line that remembers. Its hinges
//!   command: the floor of the plate that sinks dies at its line, the
//!   forces are read on it, by km of line, and the grid's kinds
//!   (`Kind::Trench`, `Kind::Arc`) are a view of it.
//!
//! Every other boundary is still read at each step from the plates'
//! motion on the grid's edges, as until version 21 (`forces::look`):
//! ridges, rifts' openings, faults, collisions' fronts. A rift's trough
//! has been an object of its own since version 11 (`rifts`).
//!
//! What is still a rule of the grid and not yet a cause, for the trench
//! itself (the next step of the same work): a trench is born wherever
//! two plates close on an edge with a floor that can sink, at once and
//! without resistance; it dies where they part; and a hinge whose edge
//! the plates' bookkeeping has moved (a block docked, a part of a plate
//! given to its neighbour) is set again on that edge (`TrenchLog`
//! counts each of these).

use super::*;

mod trench;

pub(super) use self::trench::{ARC_BEHIND_KM, RIDES, Reach, SINKS, Trenches, View};
pub use self::trench::{Birth, SLAB_FULL_KM, TrenchLog, TrenchPoint};
