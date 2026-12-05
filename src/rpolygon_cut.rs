//! Rectilinear polygon cut (decomposition) operations.
//!
//! Provides algorithms to decompose a rectilinear polygon into convex,
//! explicitly-cut, implicitly-cut, or rectangular pieces, plus a full-vertex
//! convex-decomposition baseline.
//!
//! The decomposition routines operate on the canonical even-index
//! representation of an `RPolygon`: a closed
//! rectilinear polygon with `n` boundary vertices is stored as `n / 2` points.

use std::ptr;

use crate::dllink::Dllink;
use crate::point::Point;
use crate::rdllist::RDllist;

/// Decomposes a rectilinear polygon into convex pieces.
///
/// # Arguments
///
/// * `pointset` - even-index vertices of the rectilinear polygon
/// * `is_anticlockwise` - whether the polygon is oriented anti-clockwise
///
/// # Returns
///
/// Vector of convex polygon pieces, each defined by its vertices.
#[inline]
pub fn rpolygon_cut_convex<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    rpolygon_cut_impl::<T, ConvexPolicy>(pointset, is_anticlockwise)
}

/// Decomposes a rectilinear polygon into convex pieces using explicit
/// (vertex-insertion) cuts.
#[inline]
pub fn rpolygon_cut_explicit<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    rpolygon_cut_impl::<T, ExplicitPolicy>(pointset, is_anticlockwise)
}

/// Decomposes a rectilinear polygon into convex pieces using implicit
/// (non-vertex-insertion) cuts.
#[inline]
pub fn rpolygon_cut_implicit<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    rpolygon_cut_impl::<T, ImplicitPolicy>(pointset, is_anticlockwise)
}

/// Decomposes a rectilinear polygon into rectangles.
///
/// The polygon is first decomposed into convex pieces; each convex piece is
/// then sliced into rectangles by vertical slabs between consecutive vertex
/// x-coordinates.
pub fn rpolygon_cut_rectangle<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    let convex_pieces = rpolygon_cut_convex(pointset, is_anticlockwise);
    let mut result = Vec::new();
    for piece in convex_pieces {
        result.extend(rpolygon_cut_convex_into_rectangles(
            &piece,
            is_anticlockwise,
        ));
    }
    result
}

/// Decomposes a rectilinear polygon into orthogonally convex pieces using the
/// full vertex list.
///
/// This is the full-vertex baseline of [`rpolygon_cut_convex`]. It stores and
/// traverses every boundary vertex, tests orthogonal convexity on the full
/// cycle, and cuts at the first reflex vertex when the cycle is not convex.
/// The output pieces are orthogonally convex and use full vertex lists.
pub fn rpolygon_cut_convex_full<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    if pointset.len() < 4 {
        return Vec::new();
    }

    let mut pts = pointset.to_vec();
    let mut nodes: Vec<Dllink<usize>> = Vec::with_capacity(5 * pts.len());
    for i in 0..pts.len() {
        nodes.push(Dllink::new_linked(i));
    }
    let n = nodes.len();
    for i in 0..n {
        nodes[i].next = &mut nodes[(i + 1) % n] as *mut Dllink<usize>;
        nodes[i].prev = &mut nodes[(i + n - 1) % n] as *mut Dllink<usize>;
    }

    let start: *mut Dllink<usize> = nodes.as_mut_ptr();
    let index_lists = cut_convex_full_recur(start, &mut pts, &mut nodes, is_anticlockwise);

    let mut result: Vec<Vec<Point<T, T>>> = Vec::with_capacity(index_lists.len());
    for indices in index_lists {
        let polygon: Vec<Point<T, T>> = indices.into_iter().map(|i| pts[i]).collect();
        let polygon = canonicalize_full(polygon);
        if polygon.len() >= 4 {
            result.push(polygon);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Shared scalar bound
// ---------------------------------------------------------------------------

/// Trait alias-like bound for the coordinate type used by the cut routines.
pub trait CutScalar:
    Clone
    + Copy
    + PartialOrd
    + Ord
    + std::ops::Sub<Output = Self>
    + std::ops::Mul<Output = Self>
    + num_traits::Zero
    + num_traits::Num
    + num_traits::Signed
{
}

impl<T> CutScalar for T where
    T: Clone
        + Copy
        + PartialOrd
        + Ord
        + std::ops::Sub<Output = T>
        + std::ops::Mul<Output = T>
        + num_traits::Zero
        + num_traits::Num
        + num_traits::Signed
{
}

// ---------------------------------------------------------------------------
// Internal low-level helpers
// ---------------------------------------------------------------------------

/// Collects the data indices of the cycle containing `start`.
unsafe fn collect_indices(start: *mut Dllink<usize>) -> Vec<usize> {
    let mut indices = Vec::new();
    let mut cur = start;
    loop {
        indices.push((*cur).data);
        cur = (*cur).next;
        if cur == start {
            break;
        }
    }
    indices
}

/// Finds the nearest edge to a concave vertex.
///
/// Scans from `vi` until `vcurr`, projecting `pcurr` vertically and
/// horizontally onto each edge.
fn find_min_dist_point<T>(
    lst: &[Point<T, T>],
    vcurr: *mut Dllink<usize>,
    vi: *mut Dllink<usize>,
    pcurr: Point<T, T>,
) -> (*mut Dllink<usize>, bool)
where
    T: CutScalar,
{
    let vstop = vcurr;
    let mut min_value = T::zero();
    let mut found = false;
    let mut vertical = true;
    let mut v_min = vcurr;

    let mut vi = vi;
    // SAFETY: all node pointers refer to nodes in the caller's RDllist.
    unsafe {
        while vi != vstop {
            let p0 = lst[(*(*vi).prev).data];
            let p1 = lst[(*vi).data];
            let p2 = lst[(*(*vi).next).data];
            let vec_x = p1.xcoord - pcurr.xcoord;
            let vec_y = p1.ycoord - pcurr.ycoord;

            if (p0.ycoord < pcurr.ycoord && pcurr.ycoord <= p1.ycoord)
                || (p1.ycoord <= pcurr.ycoord && pcurr.ycoord < p0.ycoord)
            {
                let dist = vec_x.abs();
                if !found || min_value > dist {
                    min_value = dist;
                    v_min = vi;
                    vertical = true;
                    found = true;
                }
            }
            if (p2.xcoord < pcurr.xcoord && pcurr.xcoord <= p1.xcoord)
                || (p1.xcoord <= pcurr.xcoord && pcurr.xcoord < p2.xcoord)
            {
                let dist = vec_y.abs();
                if !found || min_value > dist {
                    min_value = dist;
                    v_min = vi;
                    vertical = false;
                    found = true;
                }
            }
            vi = (*vi).next;
        }
    }
    (v_min, vertical)
}

/// Corner-based concavity test, shared by the convex and explicit policies.
fn find_concave_corner<T>(
    lst: &[Point<T, T>],
    vstart: *mut Dllink<usize>,
    is_anticlockwise: bool,
) -> *mut Dllink<usize>
where
    T: CutScalar,
{
    let mut vcurr = vstart;
    // SAFETY: vcurr walks the caller's circular node list.
    unsafe {
        loop {
            let vnext = (*vcurr).next;
            let vprev = (*vcurr).prev;
            let p0 = lst[(*vprev).data];
            let p1 = lst[(*vcurr).data];
            let p2 = lst[(*vnext).data];

            let area_diff = (p1.ycoord - p0.ycoord) * (p2.xcoord - p1.xcoord);
            let concave_turn = (p1.xcoord - p0.xcoord) * (p2.xcoord - p1.xcoord) < T::zero()
                || (p1.ycoord - p0.ycoord) * (p2.ycoord - p1.ycoord) < T::zero();
            if concave_turn {
                let take = if is_anticlockwise {
                    area_diff > T::zero()
                } else {
                    area_diff < T::zero()
                };
                if take {
                    return vcurr;
                }
            }
            vcurr = vnext;
            if vcurr == vstart {
                break;
            }
        }
    }
    ptr::null_mut()
}

/// Edge-based concavity test for the implicit policy.
fn find_concave_implicit<T>(
    lst: &[Point<T, T>],
    vstart: *mut Dllink<usize>,
    is_anticlockwise: bool,
) -> *mut Dllink<usize>
where
    T: CutScalar,
{
    let mut vcurr = vstart;
    // SAFETY: vcurr walks the caller's circular node list.
    unsafe {
        loop {
            let vnext = (*vcurr).next;
            let p1 = lst[(*vcurr).data];
            let p2 = lst[(*vnext).data];
            let area_diff = -(p2.ycoord - p1.ycoord) * (p2.xcoord - p1.xcoord);
            let take = if is_anticlockwise {
                area_diff > T::zero()
            } else {
                area_diff < T::zero()
            };
            if take {
                return vcurr;
            }
            vcurr = vnext;
            if vcurr == vstart {
                break;
            }
        }
    }
    ptr::null_mut()
}

/// Policy hooks that differ between the explicit and implicit cut variants.
trait CutPolicy<T: CutScalar> {
    const HAS_TRIANGLE_BASE: bool;

    fn find_concave_point(
        lst: &[Point<T, T>],
        vstart: *mut Dllink<usize>,
        is_anticlockwise: bool,
    ) -> *mut Dllink<usize>;

    fn find_min_dist_point(
        lst: &[Point<T, T>],
        vcurr: *mut Dllink<usize>,
    ) -> (*mut Dllink<usize>, bool);

    fn insert_cut(
        new_node: *mut Dllink<usize>,
        vcurr: *mut Dllink<usize>,
        v_min: *mut Dllink<usize>,
        vertical: bool,
        lst: &[Point<T, T>],
    ) -> Point<T, T>;

    fn first_target(vcurr: *mut Dllink<usize>, v_min: *mut Dllink<usize>) -> *mut Dllink<usize>;
}

struct ConvexPolicy;

impl<T: CutScalar> CutPolicy<T> for ConvexPolicy {
    const HAS_TRIANGLE_BASE: bool = true;

    fn find_concave_point(
        lst: &[Point<T, T>],
        vstart: *mut Dllink<usize>,
        is_anticlockwise: bool,
    ) -> *mut Dllink<usize> {
        find_concave_corner(lst, vstart, is_anticlockwise)
    }

    fn find_min_dist_point(
        lst: &[Point<T, T>],
        vcurr: *mut Dllink<usize>,
    ) -> (*mut Dllink<usize>, bool) {
        // SAFETY: vcurr is a valid node in the caller's list.
        unsafe { find_min_dist_point(lst, vcurr, (*vcurr).next, lst[(*vcurr).data]) }
    }

    fn insert_cut(
        new_node: *mut Dllink<usize>,
        vcurr: *mut Dllink<usize>,
        v_min: *mut Dllink<usize>,
        vertical: bool,
        lst: &[Point<T, T>],
    ) -> Point<T, T> {
        // SAFETY: all pointers are valid nodes in the caller's list.
        unsafe {
            let p_min = lst[(*v_min).data];
            let p_curr = lst[(*vcurr).data];
            if vertical {
                (*new_node).next = (*vcurr).next;
                (*new_node).prev = (*v_min).prev;
                (*(*v_min).prev).next = new_node;
                (*(*vcurr).next).prev = new_node;
                (*vcurr).next = v_min;
                (*v_min).prev = vcurr;
                Point::new(p_min.xcoord, p_curr.ycoord)
            } else {
                (*new_node).prev = (*vcurr).prev;
                (*new_node).next = (*v_min).next;
                (*(*v_min).next).prev = new_node;
                (*(*vcurr).prev).next = new_node;
                (*vcurr).prev = v_min;
                (*v_min).next = vcurr;
                Point::new(p_curr.xcoord, p_min.ycoord)
            }
        }
    }

    fn first_target(vcurr: *mut Dllink<usize>, _v_min: *mut Dllink<usize>) -> *mut Dllink<usize> {
        vcurr
    }
}

struct ExplicitPolicy;

impl<T: CutScalar> CutPolicy<T> for ExplicitPolicy {
    const HAS_TRIANGLE_BASE: bool = false;

    fn find_concave_point(
        lst: &[Point<T, T>],
        vstart: *mut Dllink<usize>,
        is_anticlockwise: bool,
    ) -> *mut Dllink<usize> {
        find_concave_corner(lst, vstart, is_anticlockwise)
    }

    fn find_min_dist_point(
        lst: &[Point<T, T>],
        vcurr: *mut Dllink<usize>,
    ) -> (*mut Dllink<usize>, bool) {
        // SAFETY: vcurr is a valid node in the caller's list.
        unsafe { find_min_dist_point(lst, vcurr, (*vcurr).next, lst[(*vcurr).data]) }
    }

    fn insert_cut(
        new_node: *mut Dllink<usize>,
        vcurr: *mut Dllink<usize>,
        v_min: *mut Dllink<usize>,
        vertical: bool,
        lst: &[Point<T, T>],
    ) -> Point<T, T> {
        ConvexPolicy::insert_cut(new_node, vcurr, v_min, vertical, lst)
    }

    fn first_target(vcurr: *mut Dllink<usize>, v_min: *mut Dllink<usize>) -> *mut Dllink<usize> {
        <ConvexPolicy as CutPolicy<T>>::first_target(vcurr, v_min)
    }
}

struct ImplicitPolicy;

impl<T: CutScalar> CutPolicy<T> for ImplicitPolicy {
    const HAS_TRIANGLE_BASE: bool = false;

    fn find_concave_point(
        lst: &[Point<T, T>],
        vstart: *mut Dllink<usize>,
        is_anticlockwise: bool,
    ) -> *mut Dllink<usize> {
        find_concave_implicit(lst, vstart, is_anticlockwise)
    }

    fn find_min_dist_point(
        lst: &[Point<T, T>],
        vcurr: *mut Dllink<usize>,
    ) -> (*mut Dllink<usize>, bool) {
        // SAFETY: vcurr is a valid node in the caller's list.
        unsafe {
            let vnext = (*vcurr).next;
            let pcurr = Point::new(lst[(*vnext).data].xcoord, lst[(*vcurr).data].ycoord);
            find_min_dist_point(lst, vcurr, (*vnext).next, pcurr)
        }
    }

    fn insert_cut(
        new_node: *mut Dllink<usize>,
        vcurr: *mut Dllink<usize>,
        v_min: *mut Dllink<usize>,
        vertical: bool,
        lst: &[Point<T, T>],
    ) -> Point<T, T> {
        // SAFETY: all pointers are valid nodes in the caller's list.
        unsafe {
            let p_min = lst[(*v_min).data];
            let pc1 = lst[(*vcurr).data];
            let pc2 = lst[(*(*vcurr).next).data];
            let p1 = Point::new(pc2.xcoord, pc1.ycoord);
            let vnext = (*vcurr).next;

            if vertical {
                (*new_node).next = vnext;
                (*new_node).prev = (*v_min).prev;
                (*(*v_min).prev).next = new_node;
                (*vnext).prev = new_node;
                (*vcurr).next = v_min;
                (*v_min).prev = vcurr;
                Point::new(p_min.xcoord, p1.ycoord)
            } else {
                (*new_node).prev = vcurr;
                (*new_node).next = (*v_min).next;
                (*(*v_min).next).prev = new_node;
                (*vcurr).next = new_node;
                (*vnext).prev = v_min;
                (*v_min).next = vnext;
                Point::new(p1.xcoord, p_min.ycoord)
            }
        }
    }

    fn first_target(_vcurr: *mut Dllink<usize>, v_min: *mut Dllink<usize>) -> *mut Dllink<usize> {
        v_min
    }
}

/// Shared recursive skeleton for the convex, explicit, and implicit variants.
fn rpolygon_cut_recur_impl<T, P>(
    v1: *mut Dllink<usize>,
    lst: &mut Vec<Point<T, T>>,
    is_anticlockwise: bool,
    rdll: &mut RDllist,
) -> Vec<Vec<usize>>
where
    T: CutScalar,
    P: CutPolicy<T>,
{
    // SAFETY: v1 is a valid node in `rdll.cycle`; nodes are never freed while
    // the recursion is active and the vector is pre-reserved (3x) so pointers
    // remain stable when new nodes are pushed.
    unsafe {
        let v2 = (*v1).next;
        if (*v2).next == v1 {
            return vec![vec![(*v1).data, (*v2).data]];
        }
        if P::HAS_TRIANGLE_BASE {
            let v3 = (*v2).next;
            if (*v3).next == v1 {
                return vec![vec![(*v1).data, (*v2).data, (*v3).data]];
            }
        }

        let vcurr = P::find_concave_point(lst, v1, is_anticlockwise);
        if vcurr.is_null() {
            return vec![collect_indices(v1)];
        }

        let (v_min, vertical) = P::find_min_dist_point(lst, vcurr);

        // Degenerate two-node split.
        {
            let p_min = lst[(*v_min).data];
            let p_curr = lst[(*vcurr).data];
            let split = if vertical
                && (*v_min).prev == (*vcurr).next
                && p_min.ycoord == p_curr.ycoord
            {
                Some(((*vcurr).next, (*v_min).next))
            } else if !vertical && (*v_min).next == (*vcurr).prev && p_min.xcoord == p_curr.xcoord {
                Some(((*v_min).next, (*v_min).prev))
            } else {
                None
            };

            if let Some((first, rest)) = split {
                let first_point = lst[(*first).data];
                if first_point.xcoord != p_min.xcoord && first_point.ycoord != p_min.ycoord {
                    (*first).next = v_min;
                    (*first).prev = v_min;
                    (*v_min).next = first;
                    (*v_min).prev = first;
                    if vertical {
                        (*vcurr).next = rest;
                        (*rest).prev = vcurr;
                    } else {
                        (*vcurr).prev = rest;
                        (*rest).next = vcurr;
                    }
                    let mut left =
                        rpolygon_cut_recur_impl::<T, P>(first, lst, is_anticlockwise, rdll);
                    let right = rpolygon_cut_recur_impl::<T, P>(vcurr, lst, is_anticlockwise, rdll);
                    left.extend(right);
                    return left;
                }
            }
        }

        let n = lst.len();
        // The arena is pre-reserved to `3 * n`, and a decomposition makes at
        // most `n - 2` cuts, so this capacity check must always hold. Keeping
        // it explicit documents that pushing will not move existing nodes.
        assert!(
            rdll.cycle.len() < rdll.cycle.capacity(),
            "node arena exhausted during decomposition"
        );
        let new_index = rdll.push_linked(n);
        let new_node: *mut Dllink<usize> = rdll.get_mut(new_index);

        let p_new = P::insert_cut(new_node, vcurr, v_min, vertical, lst);
        lst.push(p_new);

        let first = P::first_target(vcurr, v_min);
        let mut left = rpolygon_cut_recur_impl::<T, P>(first, lst, is_anticlockwise, rdll);
        let right = rpolygon_cut_recur_impl::<T, P>(new_node, lst, is_anticlockwise, rdll);
        left.extend(right);
        left
    }
}

fn rpolygon_cut_impl<T, P>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
    P: CutPolicy<T>,
{
    if pointset.len() < 2 {
        return Vec::new();
    }

    let mut lst = pointset.to_vec();
    let mut rdll = RDllist::new(lst.len(), false);
    let first: *mut Dllink<usize> = rdll.get_mut(0);

    let index_lists = rpolygon_cut_recur_impl::<T, P>(first, &mut lst, is_anticlockwise, &mut rdll);

    index_lists
        .into_iter()
        .map(|indices| indices.into_iter().map(|i| lst[i]).collect())
        .collect()
}

/// Slices a convex rectilinear piece into rectangles by vertical slabs.
///
/// A convex rectilinear piece is x-monotone, so its intersection with a
/// vertical slab between consecutive vertex x-coordinates is one rectangle.
fn rpolygon_cut_convex_into_rectangles<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Vec<Point<T, T>>>
where
    T: CutScalar,
{
    let mut result = Vec::new();
    if pointset.len() < 2 {
        return result;
    }

    let mut xcoords: Vec<T> = pointset.iter().map(|p| p.xcoord).collect();
    xcoords.sort();
    xcoords.dedup();

    for index in 0..xcoords.len().saturating_sub(1) {
        let x_left = xcoords[index];
        let x_right = xcoords[index + 1];

        let mut ycoords: Vec<T> = Vec::new();
        for i in 0..pointset.len() {
            let current = pointset[i];
            let next = pointset[(i + 1) % pointset.len()];
            let x_min = if current.xcoord < next.xcoord {
                current.xcoord
            } else {
                next.xcoord
            };
            let x_max = if current.xcoord > next.xcoord {
                current.xcoord
            } else {
                next.xcoord
            };
            if x_min <= x_left && x_right <= x_max {
                ycoords.push(current.ycoord);
            }
        }
        ycoords.sort();

        let mut i = 0;
        while i + 1 < ycoords.len() {
            if ycoords[i] == ycoords[i + 1] {
                i += 2;
                continue;
            }
            let rectangle = if is_anticlockwise {
                vec![
                    Point::new(x_left, ycoords[i]),
                    Point::new(x_right, ycoords[i + 1]),
                ]
            } else {
                vec![
                    Point::new(x_left, ycoords[i + 1]),
                    Point::new(x_right, ycoords[i]),
                ]
            };
            result.push(rectangle);
            i += 2;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Full-vertex baseline
// ---------------------------------------------------------------------------

/// Removes consecutive duplicates and collinear vertices from a full boundary.
fn canonicalize_full<T>(mut pts: Vec<Point<T, T>>) -> Vec<Point<T, T>>
where
    T: Clone + Copy + PartialEq + Ord,
{
    let mut changed = true;
    while changed && pts.len() >= 2 {
        changed = false;
        let n = pts.len();
        for i in 0..n {
            let j = (i + 1) % n;
            if pts[i] == pts[j] {
                pts.remove(j);
                changed = true;
                break;
            }
        }
    }
    if pts.len() < 4 {
        return pts;
    }

    changed = true;
    while changed && pts.len() >= 4 {
        changed = false;
        let n = pts.len();
        for i in 0..n {
            let a = pts[(i + n - 1) % n];
            let b = pts[i];
            let c = pts[(i + 1) % n];
            if (a.xcoord == b.xcoord && b.xcoord == c.xcoord)
                || (a.ycoord == b.ycoord && b.ycoord == c.ycoord)
            {
                pts.remove(i);
                changed = true;
                break;
            }
        }
    }
    pts
}

fn cycle_is_monotone<T, F>(start: *mut Dllink<usize>, pts: &[Point<T, T>], key: F) -> bool
where
    T: Copy + Ord,
    F: Fn(&Point<T, T>) -> T,
{
    // SAFETY: nodes form a closed cycle in the caller's arena.
    unsafe {
        let mut min_node = start;
        let mut max_node = start;
        let mut cur = (*start).next;
        while cur != start {
            let value = key(&pts[(*cur).data]);
            if value < key(&pts[(*min_node).data]) {
                min_node = cur;
            }
            if value > key(&pts[(*max_node).data]) {
                max_node = cur;
            }
            cur = (*cur).next;
        }

        let mut cur = min_node;
        while cur != max_node {
            if key(&pts[(*cur).data]) > key(&pts[(*(*cur).next).data]) {
                return false;
            }
            cur = (*cur).next;
        }
        let mut cur = max_node;
        while cur != min_node {
            if key(&pts[(*cur).data]) < key(&pts[(*(*cur).next).data]) {
                return false;
            }
            cur = (*cur).next;
        }
    }
    true
}

fn cycle_is_convex<T>(start: *mut Dllink<usize>, pts: &[Point<T, T>]) -> bool
where
    T: Copy + Ord,
{
    cycle_is_monotone(start, pts, |p| p.xcoord) && cycle_is_monotone(start, pts, |p| p.ycoord)
}

fn reflex_node<T>(
    start: *mut Dllink<usize>,
    pts: &[Point<T, T>],
    is_anticlockwise: bool,
) -> *mut Dllink<usize>
where
    T: CutScalar,
{
    // SAFETY: nodes form a closed cycle in the caller's arena.
    unsafe {
        let mut cur = start;
        loop {
            let a = pts[(*(*cur).prev).data];
            let b = pts[(*cur).data];
            let c = pts[(*(*cur).next).data];
            let cross = (b.xcoord - a.xcoord) * (c.ycoord - b.ycoord)
                - (b.ycoord - a.ycoord) * (c.xcoord - b.xcoord);
            if (is_anticlockwise && cross < T::zero()) || (!is_anticlockwise && cross > T::zero()) {
                return cur;
            }
            if (*cur).next == start {
                break;
            }
            cur = (*cur).next;
        }
    }
    ptr::null_mut()
}

struct CutTarget<T> {
    edge_start: *mut Dllink<usize>,
    vertical: bool,
    distance: T,
}

fn find_cut_target<T>(
    start: *mut Dllink<usize>,
    reflex: *mut Dllink<usize>,
    pts: &[Point<T, T>],
) -> CutTarget<T>
where
    T: CutScalar,
{
    // SAFETY: all node pointers refer to the caller's cycle.
    unsafe {
        let v = pts[(*reflex).data];

        let mut horizontal_dir: i8 = 0;
        let mut vertical_dir: i8 = 0;
        for neighbor in [(*reflex).prev, (*reflex).next] {
            let q = pts[(*neighbor).data];
            if q.ycoord == v.ycoord && q.xcoord != v.xcoord {
                horizontal_dir = if q.xcoord > v.xcoord { 1 } else { -1 };
            }
            if q.xcoord == v.xcoord && q.ycoord != v.ycoord {
                vertical_dir = if q.ycoord > v.ycoord { 1 } else { -1 };
            }
        }

        let mut best = CutTarget {
            edge_start: ptr::null_mut(),
            vertical: true,
            distance: T::zero(),
        };
        let mut found = false;

        let mut a = start;
        loop {
            let b = (*a).next;
            if a != reflex && b != reflex {
                let pa = pts[(*a).data];
                let pb = pts[(*b).data];
                if pa.xcoord == pb.xcoord {
                    let lo = if pa.ycoord < pb.ycoord {
                        pa.ycoord
                    } else {
                        pb.ycoord
                    };
                    let hi = if pa.ycoord > pb.ycoord {
                        pa.ycoord
                    } else {
                        pb.ycoord
                    };
                    if lo <= v.ycoord && v.ycoord <= hi {
                        let delta = pa.xcoord - v.xcoord;
                        let sign: i8 = if delta > T::zero() {
                            1
                        } else if delta < T::zero() {
                            -1
                        } else {
                            0
                        };
                        if horizontal_dir == 0 || sign * horizontal_dir < 0 {
                            let dist = delta.abs();
                            if !found || dist < best.distance {
                                best = CutTarget {
                                    edge_start: a,
                                    vertical: true,
                                    distance: dist,
                                };
                                found = true;
                            }
                        }
                    }
                } else if pa.ycoord == pb.ycoord {
                    let lo = if pa.xcoord < pb.xcoord {
                        pa.xcoord
                    } else {
                        pb.xcoord
                    };
                    let hi = if pa.xcoord > pb.xcoord {
                        pa.xcoord
                    } else {
                        pb.xcoord
                    };
                    if lo <= v.xcoord && v.xcoord <= hi {
                        let delta = pa.ycoord - v.ycoord;
                        let sign: i8 = if delta > T::zero() {
                            1
                        } else if delta < T::zero() {
                            -1
                        } else {
                            0
                        };
                        if vertical_dir == 0 || sign * vertical_dir < 0 {
                            let dist = delta.abs();
                            if !found || dist < best.distance {
                                best = CutTarget {
                                    edge_start: a,
                                    vertical: false,
                                    distance: dist,
                                };
                                found = true;
                            }
                        }
                    }
                }
            }
            a = b;
            if a == start {
                break;
            }
        }
        best
    }
}

fn cut_convex_full_recur<T>(
    start: *mut Dllink<usize>,
    pts: &mut Vec<Point<T, T>>,
    nodes: &mut Vec<Dllink<usize>>,
    is_anticlockwise: bool,
) -> Vec<Vec<usize>>
where
    T: CutScalar,
{
    if cycle_is_convex(start, pts) {
        // SAFETY: start belongs to the caller's cycle.
        return vec![unsafe { collect_indices(start) }];
    }

    let reflex = reflex_node(start, pts, is_anticlockwise);
    if reflex.is_null() {
        return vec![unsafe { collect_indices(start) }];
    }

    let target = find_cut_target(start, reflex, pts);
    if target.edge_start.is_null() {
        return vec![unsafe { collect_indices(start) }];
    }

    // SAFETY: all node pointers refer to `nodes`, which is pre-reserved so
    // pushing the four new nodes cannot move existing ones.
    unsafe {
        let a = target.edge_start;
        let b = (*a).next;
        let before_reflex = (*reflex).prev;
        let after_reflex = (*reflex).next;
        let pa = pts[(*a).data];
        let v = pts[(*reflex).data];

        let cut_point = if target.vertical {
            Point::new(pa.xcoord, v.ycoord)
        } else {
            Point::new(v.xcoord, pa.ycoord)
        };
        let cut_index = pts.len();
        pts.push(cut_point);

        assert!(
            nodes.len() + 4 <= nodes.capacity(),
            "full-vertex node arena exhausted during decomposition"
        );
        let base = nodes.len();
        nodes.push(Dllink::new_linked((*reflex).data));
        nodes.push(Dllink::new_linked(cut_index));
        nodes.push(Dllink::new_linked(cut_index));
        nodes.push(Dllink::new_linked((*reflex).data));

        let v1 = nodes.as_mut_ptr().add(base);
        let p1 = nodes.as_mut_ptr().add(base + 1);
        let p2 = nodes.as_mut_ptr().add(base + 2);
        let v2 = nodes.as_mut_ptr().add(base + 3);

        (*v1).next = after_reflex;
        (*after_reflex).prev = v1;
        (*a).next = p1;
        (*p1).prev = a;
        (*p1).next = v1;
        (*v1).prev = p1;

        (*b).prev = p2;
        (*p2).next = b;
        (*before_reflex).next = v2;
        (*v2).prev = before_reflex;
        (*v2).next = p2;
        (*p2).prev = v2;

        let mut left = cut_convex_full_recur(v1, pts, nodes, is_anticlockwise);
        let right = cut_convex_full_recur(p2, pts, nodes, is_anticlockwise);
        left.extend(right);
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpolygon::{
        is_canonical, rpolygon_expand, rpolygon_is_anticlockwise, rpolygon_is_convex, RPolygon,
    };

    fn twelve_point_full() -> Vec<Point<i32, i32>> {
        vec![
            Point::new(-1, 1),
            Point::new(0, 1),
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(1, -1),
            Point::new(3, -1),
            Point::new(3, 0),
            Point::new(4, 0),
            Point::new(4, 1),
            Point::new(6, 1),
            Point::new(6, 2),
            Point::new(5, 2),
            Point::new(5, 5),
            Point::new(4, 5),
            Point::new(4, 4),
            Point::new(3, 4),
            Point::new(3, 2),
            Point::new(2, 2),
            Point::new(2, 3),
            Point::new(1, 3),
            Point::new(1, 2),
            Point::new(0, 2),
            Point::new(0, 3),
            Point::new(-1, 3),
        ]
    }

    fn even_index(full: &[Point<i32, i32>]) -> Vec<Point<i32, i32>> {
        full.iter().step_by(2).cloned().collect()
    }

    fn area_x2(points: &[Point<i32, i32>]) -> i32 {
        crate::polygon::Polygon::new(points).signed_area_x2()
    }

    #[test]
    fn test_expand_restores_full_boundary() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let expanded = rpolygon_expand(&stored);
        assert_eq!(expanded, full);
    }

    #[test]
    fn test_convex_cut_twelve_point() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let ccw = rpolygon_is_anticlockwise(&stored);
        assert!(ccw);
        assert!(!rpolygon_is_convex(&stored));
        assert_eq!(RPolygon::new(&stored).signed_area(), 20);

        let pieces = rpolygon_cut_convex(&stored, ccw);
        assert_eq!(pieces.len(), 3);
        let mut areas: Vec<i32> = pieces
            .iter()
            .map(|piece| {
                assert!(rpolygon_is_convex(piece));
                RPolygon::new(piece).signed_area()
            })
            .collect();
        areas.sort();
        assert_eq!(areas, vec![1, 9, 10]);
        let total: i32 = areas.iter().sum();
        assert_eq!(total, 20);
    }

    #[test]
    fn test_rectangle_cut_twelve_point() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let ccw = rpolygon_is_anticlockwise(&stored);

        let pieces = rpolygon_cut_rectangle(&stored, ccw);
        assert_eq!(pieces.len(), 7);
        let mut areas: Vec<i32> = Vec::new();
        for piece in &pieces {
            assert_eq!(piece.len(), 2);
            assert_ne!(piece[0].xcoord, piece[1].xcoord);
            assert_ne!(piece[0].ycoord, piece[1].ycoord);
            let area = RPolygon::new(piece).signed_area();
            assert!(area > 0);
            areas.push(area);
        }
        areas.sort();
        assert_eq!(areas, vec![1, 1, 2, 2, 4, 4, 6]);
        assert_eq!(areas.iter().sum::<i32>(), 20);
    }

    #[test]
    fn test_explicit_cut_preserves_area() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let ccw = rpolygon_is_anticlockwise(&stored);
        let pieces = rpolygon_cut_explicit(&stored, ccw);
        assert!(!pieces.is_empty());
        let mut total = 0;
        for piece in &pieces {
            assert!(rpolygon_is_convex(piece));
            total += RPolygon::new(piece).signed_area();
        }
        assert_eq!(total, 20);
    }

    #[test]
    fn test_implicit_cut_preserves_area() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let ccw = rpolygon_is_anticlockwise(&stored);
        let pieces = rpolygon_cut_implicit(&stored, ccw);
        assert!(!pieces.is_empty());
        let mut total = 0;
        for piece in &pieces {
            assert!(rpolygon_is_convex(piece));
            assert!(is_canonical(piece));
            total += RPolygon::new(piece).signed_area();
        }
        assert_eq!(total, 20);
    }

    fn comb_full(k: usize) -> Vec<Point<i32, i32>> {
        let w = 2 * k as i32 + 1;
        let h = 2;
        let mut full = vec![Point::new(0, 0), Point::new(w, 0), Point::new(w, h)];
        let mut x = w;
        for _ in 0..k {
            x -= 1;
            full.push(Point::new(x, h));
            full.push(Point::new(x, h - 1));
            x -= 1;
            full.push(Point::new(x, h - 1));
            full.push(Point::new(x, h));
        }
        full.push(Point::new(0, h));
        full
    }

    #[test]
    fn test_full_convex_decomposition_preserves_area() {
        let full = twelve_point_full();
        let ccw = area_x2(&full) > 0;
        let pieces = rpolygon_cut_convex_full(&full, ccw);
        assert!(!pieces.is_empty());
        let mut total = 0;
        for piece in &pieces {
            assert!(piece.len() >= 4);
            assert!(rpolygon_is_convex(piece));
            total += area_x2(piece);
        }
        assert_eq!(total, area_x2(&full));

        for k in [1, 2, 4, 8, 16] {
            let full = comb_full(k);
            let ccw = area_x2(&full) > 0;
            let pieces = rpolygon_cut_convex_full(&full, ccw);
            assert!(!pieces.is_empty(), "comb k={k}");
            let mut total = 0;
            for piece in &pieces {
                assert!(rpolygon_is_convex(piece));
                total += area_x2(piece);
            }
            assert_eq!(total, area_x2(&full), "comb k={k}");
        }
    }

    #[test]
    fn test_full_and_even_index_cuts_agree() {
        let full = twelve_point_full();
        let stored = even_index(&full);
        let ccw = area_x2(&full) > 0;

        let even_pieces = rpolygon_cut_convex(&stored, ccw);
        let full_pieces = rpolygon_cut_convex_full(&full, ccw);

        let even_total: i32 = even_pieces
            .iter()
            .map(|piece| area_x2(&rpolygon_expand(piece)))
            .sum();
        let full_total: i32 = full_pieces.iter().map(|piece| area_x2(piece)).sum();
        assert_eq!(even_total, full_total);
        assert_eq!(even_total, area_x2(&full));
    }
}
