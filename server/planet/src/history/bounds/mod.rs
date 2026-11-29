//! The plates' boundaries as objects (versions 22 and 23, the lead's 29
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
//! **Born and dead for a cause** (version 23). A trench is born of a
//! compressive front that gave way (an edge the forces press harder
//! than its floor holds, two steps running: `forces::drive_from`,
//! `Trenches::bear`), of a margin that gave way (version 17), or runs
//! on along its edge onto floor heavy enough to sink. It dies where its
//! plates are torn apart, where the floor at its hinge is too young to
//! carry its slab, where light crust broke the slab off, where crust
//! that cannot sink jams it. The free trench at 2 mm a year is gone.
//!
//! **One line for one front** (version 24): a trench is born whole of
//! the front that gives way (forced by the slab a trench begins with,
//! and torn at its free ends), lengthens only at its tips where the
//! front beyond gave way, and never in gaps nor along a third plate's
//! edge (`trench`). **Ridges and their transform faults are objects**
//! (version 24, `ridge`): the grid watches them as it watches the
//! trenches (a cell beside a crest is a ridge's segment or a step), new
//! floor is born at their line, and the detail stage draws their steps
//! as the model wrote them.
//!
//! **The grid outlines a plate, it does not draw its lines** (version
//! 25). Until then every line took its shape from the grid's outline
//! of its plates: born on the sides of the grid (a staircase where the
//! edge is askew), run on at its tips along that outline (round the
//! corners of a plate, into rings), set again where the bookkeeping
//! moved the outline (a docked block, a part given away by a size
//! threshold), its ridge segments cut where the staircase strayed half
//! a cell. Now a tear runs as a crack does, straight through the floor
//! that gave way (`trench::taut`, within a cell: what the grid knows),
//! a trench or a ridge runs on only ahead of its tip (`trench::ahead`),
//! and a hinge whose edge the bookkeeping moved is lost, not laid again
//! on the moved outline (`TrenchLog::loose` still counts each case).
//! The jump of a jammed trench behind its block and the small plates'
//! causes are the next steps of the same work.
//!
//! **The edge beside a trench is that trench's** (version 26): the edge
//! of two plates the grid shows beside the line of a trench of theirs,
//! within the hinge's domain, is no front and gives no trench of its own
//! (`trench`): its slab takes their closing there. A trench is born only
//! where two plates' front stands clear of any trench of theirs.

use super::*;

mod ridge;
mod trench;

pub use self::ridge::{RidgeBirth, RidgeLog, RidgePoint};
pub(super) use self::ridge::{RidgeView, Ridges, SEGMENT, STEP};
pub(super) use self::trench::{ARC_BEHIND_KM, RIDES, Reach, SINKS, Trenches, View};
pub use self::trench::{Birth, SLAB_FULL_KM, TrenchLog, TrenchPoint};
