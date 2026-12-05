//! Monotone and convex hulls of rectilinear polygons.
//!
//! Ports the C++ `rpolygon_hull.hpp` algorithms:
//!
//! * `rpolygon_make_monotone_hull` walks the circular doubly-linked boundary
//!   and removes vertices that violate monotonicity in the requested
//!   direction (or that form the wrong turn direction).
//! * `rpolygon_make_convex_hull` first makes the polygon x-monotone and then
//!   y-monotone.

use std::ptr;

use crate::dllink::Dllink;
use crate::point::Point;
use crate::rdllist::RDllist;

/// Remove even-index points that lie on a straight boundary edge.
///
/// With the x-first even-index representation, two consecutive points sharing
/// `y` make the second point collinear, while sharing `x` makes the first
/// point collinear. Removing them leaves the polygon unchanged.
fn drop_collinear_points<T>(mut points: Vec<Point<T, T>>) -> Vec<Point<T, T>>
where
    T: Clone + Copy + PartialEq,
{
    let mut changed = true;
    while changed && points.len() > 2 {
        changed = false;
        let n = points.len();
        for i in 0..n {
            let j = (i + 1) % n;
            if points[i].ycoord == points[j].ycoord {
                points.remove(j);
            } else if points[i].xcoord == points[j].xcoord {
                points.remove(i);
            } else {
                continue;
            }
            changed = true;
            break;
        }
    }
    points
}

unsafe fn detach_node(node: *mut Dllink<usize>) {
    let next = (*node).next;
    let prev = (*node).prev;
    (*prev).next = next;
    (*next).prev = prev;
    (*node).next = ptr::null_mut();
    (*node).prev = ptr::null_mut();
}

/// Removes concave vertices iteratively until the polygon becomes monotone
/// in a given direction.
///
/// Walks the circular boundary from the minimum to the maximum vertex in the
/// direction given by `dir` (and back), detaching every vertex that violates
/// monotonicity or has the wrong turn direction. The cross-product test is
///
/// $$\text{cross} = (y_i - y_{i-1}) \cdot (x_{i+1} - x_i)$$
///
/// # Arguments
///
/// * `pointset` - The input polygon vertices
/// * `is_anticlockwise` - Whether the polygon is oriented anti-clockwise
/// * `dir` - A closure extracting the comparison coordinates from a point
pub fn rpolygon_make_monotone_hull<T, F>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
    dir: F,
) -> Vec<Point<T, T>>
where
    T: Clone
        + Copy
        + PartialOrd
        + Ord
        + num_traits::Num
        + std::ops::Sub<Output = T>
        + std::ops::Add<Output = T>
        + std::ops::Mul<Output = T>,
    F: Fn(&Point<T, T>) -> (T, T),
{
    if pointset.len() <= 3 {
        return drop_collinear_points(pointset.to_vec());
    }

    let (min_index, min_point) = pointset
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| dir(a).cmp(&dir(b)))
        .unwrap();
    let (max_index, _) = pointset
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| dir(a).cmp(&dir(b)))
        .unwrap();
    let min_point = *min_point;

    let mut rdll = RDllist::new(pointset.len(), false);
    let node_min: *mut Dllink<usize> = rdll.get_mut(min_index);
    let node_max: *mut Dllink<usize> = rdll.get_mut(max_index);

    // `cmp(x, y)` is `x >= y` in both winding directions.
    let cmp = |x: T, y: T| x >= y;
    let cmp_area_ccw = |a: T| a >= T::zero();
    let cmp_area_cw = |a: T| a <= T::zero();

    let process = |vcurr_start: *mut Dllink<usize>,
                   vstop: *mut Dllink<usize>,
                   cmp_area: &dyn Fn(T) -> bool| {
        let mut vcurr = vcurr_start;
        while vcurr != vstop {
            // SAFETY: every node lives in `rdll.cycle` for the duration of this
            // function and is only detached, never freed.
            unsafe {
                let vnext = (*vcurr).next;
                let vprev = (*vcurr).prev;
                let p0 = pointset[(*vprev).data];
                let p1 = pointset[(*vcurr).data];
                let p2 = pointset[(*vnext).data];

                let d0 = dir(&p0);
                let d1 = dir(&p1);
                let d2 = dir(&p2);

                if cmp(d1.0, d2.0) || cmp(d0.0, d1.0) {
                    let area_diff = (p1.ycoord - p0.ycoord) * (p2.xcoord - p1.xcoord);
                    if cmp_area(area_diff) {
                        detach_node(vcurr);
                        vcurr = vprev;
                    } else {
                        vcurr = vnext;
                    }
                } else {
                    vcurr = vnext;
                }
            }
        }
    };

    if is_anticlockwise {
        process(node_min, node_max, &cmp_area_ccw);
        process(node_max, node_min, &cmp_area_ccw);
    } else {
        process(node_min, node_max, &cmp_area_cw);
        process(node_max, node_min, &cmp_area_cw);
    }

    let mut result = vec![min_point];
    // Collect every node after `node_min`, stopping when the cycle closes.
    // SAFETY: as above; detached nodes are skipped by the re-linked cycle.
    unsafe {
        let mut cur = (*node_min).next;
        while cur != node_min {
            result.push(pointset[(*cur).data]);
            cur = (*cur).next;
        }
    }
    drop_collinear_points(result)
}

/// Computes an x-monotone hull of a polygon by removing vertices that break
/// monotonicity in x.
pub fn rpolygon_make_xmonotone_hull<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Point<T, T>>
where
    T: Clone
        + Copy
        + PartialOrd
        + Ord
        + num_traits::Num
        + std::ops::Sub<Output = T>
        + std::ops::Add<Output = T>
        + std::ops::Mul<Output = T>,
{
    rpolygon_make_monotone_hull(pointset, is_anticlockwise, |p: &Point<T, T>| {
        (p.xcoord, p.ycoord)
    })
}

/// Computes a y-monotone hull of a polygon by removing vertices that break
/// monotonicity in y.
pub fn rpolygon_make_ymonotone_hull<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Point<T, T>>
where
    T: Clone
        + Copy
        + PartialOrd
        + Ord
        + num_traits::Num
        + std::ops::Sub<Output = T>
        + std::ops::Add<Output = T>
        + std::ops::Mul<Output = T>,
{
    rpolygon_make_monotone_hull(pointset, is_anticlockwise, |p: &Point<T, T>| {
        (p.ycoord, p.xcoord)
    })
}

/// Computes the rectilinearly convex hull of a polygon.
///
/// Mirrors the C++ algorithm: apply the x-monotone hull first, then the
/// y-monotone hull to the result.
///
/// # Arguments
///
/// * `pointset` - The input polygon vertices
/// * `is_anticlockwise` - Whether the polygon is oriented anti-clockwise
pub fn rpolygon_make_convex_hull<T>(
    pointset: &[Point<T, T>],
    is_anticlockwise: bool,
) -> Vec<Point<T, T>>
where
    T: Clone
        + Copy
        + PartialOrd
        + Ord
        + num_traits::Num
        + std::ops::Sub<Output = T>
        + std::ops::Add<Output = T>
        + std::ops::Mul<Output = T>,
{
    let xmono_hull = rpolygon_make_xmonotone_hull(pointset, is_anticlockwise);
    rpolygon_make_ymonotone_hull(&xmono_hull, is_anticlockwise)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_convex_hull_triangle() {
        // A rectilinear L-shaped (3 stored point) polygon.
        let pts = vec![Point::new(0, 0), Point::new(2, 1), Point::new(1, 2)];
        let result = rpolygon_make_convex_hull(&pts, true);
        assert!(result.len() <= 3);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_make_convex_hull_square() {
        let pts = vec![
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(1, 1),
            Point::new(0, 1),
        ];
        let result = rpolygon_make_convex_hull(&pts, true);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_make_xmonotone_hull_simple() {
        let pts = vec![
            Point::new(0, 0),
            Point::new(2, 0),
            Point::new(2, 2),
            Point::new(0, 2),
        ];
        let result = rpolygon_make_xmonotone_hull(&pts, true);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_make_ymonotone_hull_simple() {
        let pts = vec![
            Point::new(0, 0),
            Point::new(2, 0),
            Point::new(2, 2),
            Point::new(0, 2),
        ];
        let result = rpolygon_make_ymonotone_hull(&pts, true);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_monotone_hull_removes_concavity() {
        // L-shape: the convex hull should drop the inner corner.
        let pts = vec![
            Point::new(0, 0),
            Point::new(2, 0),
            Point::new(2, 1),
            Point::new(1, 1),
            Point::new(1, 2),
            Point::new(0, 2),
        ];
        let hull = rpolygon_make_convex_hull(&pts, true);
        assert!(crate::rpolygon::rpolygon_is_convex(&hull));
        assert!(hull.len() < pts.len());
    }
}
