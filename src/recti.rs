//! Top-level geometry types and generic free functions.
//!
//! This module mirrors the C++ `recti/recti.hpp` and `recti/generic.hpp`
//! headers: [`Rectangle`](crate::vlsi_ops::Rectangle),
//! [`HSegment`](crate::vlsi_ops::HSegment),
//! [`VSegment`](crate::vlsi_ops::VSegment), overlap detection, and the generic
//! `overlap` / `contain` / `intersection` / `min_dist` / `min_dist_change` /
//! `nearest` / `measure_of` / `center` / `lower` / `upper` helpers.

pub use crate::generic::{
    center, contain, intersection, lower, measure_of, min_dist, min_dist_change, my_abs, nearest,
    overlap, upper, Center, Contain, LowerCorner, Measure, MinDist, MinDistChange, Nearest,
    Overlap, UpperCorner,
};
pub use crate::interval::{Intersect, Interval};
pub use crate::vlsi_ops::{detect_overlap, HSegment, Rectangle, VSegment};
