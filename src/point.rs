use super::Vector2;
use crate::generic::{Contain, Displacement, MinDist, Overlap};
use crate::interval::{Enlarge, Hull, Intersect, Interval};
use core::ops::{Add, AddAssign, Neg, Sub, SubAssign};
use num_traits::Num;

#[cfg(test)]
use core::hash;

/// Generic Point struct with x and y coordinates
///
/// This struct represents a point in 2D space with coordinates of potentially different types.
/// It provides various operations and functionalities for working with points, such as
/// comparison operators, arithmetic operators, flipping, overlap checking, distance calculation, and more.
///
/// ```svgbob
///        y
///        ^
///        |
///        |
///   (x,y)*-----> x
///        |
///        |
///        O-----> x
/// ```
///
/// Properties:
///
/// * `xcoord`: The x-coordinate of the point
/// * `ycoord`: The y-coordinate of the point
///
/// # Examples
///
/// ```
/// use physdes::point::Point;
///
/// let p = Point::new(3, 4);
/// assert_eq!(p.xcoord, 3);
/// assert_eq!(p.ycoord, 4);
/// ```
#[derive(PartialEq, Eq, Copy, PartialOrd, Ord, Clone, Hash, Debug, Default)]
#[repr(C)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
pub struct Point<T1, T2> {
    /// x portion of the Point object
    pub xcoord: T1,
    /// y portion of the Point object
    pub ycoord: T2,
}

impl<T1, T2> Point<T1, T2> {
    /// Creates a new Point with the given x and y coordinates
    ///
    /// # Arguments
    ///
    /// * `xcoord` - The x-coordinate of the point
    /// * `ycoord` - The y-coordinate of the point
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// assert_eq!(Point::new(3, 4).xcoord, 3);
    /// assert_eq!(Point::new(3, 4).ycoord, 4);
    /// ```
    #[inline]
    pub const fn new(xcoord: T1, ycoord: T2) -> Self {
        Point { xcoord, ycoord }
    }

    /// Returns a reference to the x-coordinate
    #[inline]
    pub fn xcoord(&self) -> &T1 {
        &self.xcoord
    }

    /// Returns a reference to the y-coordinate
    #[inline]
    pub fn ycoord(&self) -> &T2 {
        &self.ycoord
    }

    /// Returns a mutable reference to the x-coordinate
    #[inline]
    pub fn xcoord_mut(&mut self) -> &mut T1 {
        &mut self.xcoord
    }

    /// Returns a mutable reference to the y-coordinate
    #[inline]
    pub fn ycoord_mut(&mut self) -> &mut T2 {
        &mut self.ycoord
    }

    /// Flips the coordinates according to xcoord-ycoord diagonal line
    ///
    /// $$(x, y) \to (y, x)$$
    ///
    /// Returns a new Point with x and y coordinates swapped
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// let p = Point::new(1, 2);
    /// assert_eq!(p.flip_xy(), Point::new(2, 1));
    /// ```
    #[inline]
    pub fn flip_xy(&self) -> Point<T2, T1>
    where
        T1: Clone,
        T2: Clone,
    {
        Point {
            xcoord: self.ycoord.clone(),
            ycoord: self.xcoord.clone(),
        }
    }

    /// Flips according to ycoord-axis (negates x-coordinate)
    ///
    /// $$(x, y) \to (-x, y)$$
    ///
    /// Returns a new Point with x-coordinate negated
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// let p = Point::new(3, 4);
    /// assert_eq!(p.flip_y(), Point::new(-3, 4));
    /// ```
    #[inline]
    pub fn flip_y(&self) -> Point<T1, T2>
    where
        T1: Clone + Neg<Output = T1>,
        T2: Clone,
    {
        Point {
            xcoord: -self.xcoord.clone(),
            ycoord: self.ycoord.clone(),
        }
    }
}

impl<T1: std::fmt::Display, T2: std::fmt::Display> std::fmt::Display for Point<T1, T2> {
    /// Formats the point as `(x, y)`.
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.xcoord, self.ycoord)
    }
}

impl<T1, T2, U1, U2> Overlap<Point<U1, U2>> for Point<T1, T2>
where
    T1: Overlap<U1>,
    T2: Overlap<U2>,
{
    /// Points overlap iff both coordinates overlap: $x_1 \cap x_2 \land y_1 \cap y_2$
    #[inline]
    fn overlaps(&self, other: &Point<U1, U2>) -> bool {
        self.xcoord.overlaps(&other.xcoord) && self.ycoord.overlaps(&other.ycoord)
    }
}

impl<T1, T2, U1, U2> Contain<Point<U1, U2>> for Point<T1, T2>
where
    T1: Contain<U1>,
    T2: Contain<U2>,
{
    #[inline]
    fn contains(&self, other: &Point<U1, U2>) -> bool {
        self.xcoord.contains(&other.xcoord) && self.ycoord.contains(&other.ycoord)
    }
}

impl<T1, T2, U1, U2> MinDist<Point<U1, U2>> for Point<T1, T2>
where
    T1: MinDist<U1>,
    T2: MinDist<U2>,
{
    /// Manhattan distance: $d = |x_1 - x_2| + |y_1 - y_2|$
    #[inline]
    fn min_dist_with(&self, other: &Point<U1, U2>) -> u32 {
        self.xcoord.min_dist_with(&other.xcoord) + self.ycoord.min_dist_with(&other.ycoord)
    }
}

impl<T1, T2> Displacement<Point<T1, T2>> for Point<T1, T2>
where
    T1: Displacement<T1, Output = T1>,
    T2: Displacement<T2, Output = T2>,
{
    type Output = Vector2<T1, T2>;

    /// Displacement vector between two points:
    ///
    /// $$\vec{d} = (x_1 - x_2,\; y_1 - y_2)$$
    #[inline]
    fn displace(&self, other: &Point<T1, T2>) -> Self::Output {
        Self::Output::new(
            self.xcoord.displace(&other.xcoord),
            self.ycoord.displace(&other.ycoord),
        )
    }
}

impl<T1, T2> Hull<Point<T1, T2>> for Point<T1, T2>
where
    T1: Hull<T1>,
    T2: Hull<T2>,
{
    type Output = Point<T1::Output, T2::Output>;

    /// Component-wise hull (bounding box) of two points:
    ///
    /// $$\text{hull}(A,B) = (\min(A_x,B_x)..\max(A_x,B_x),\; \min(A_y,B_y)..\max(A_y,B_y))$$
    #[inline]
    fn hull_with(&self, other: &Point<T1, T2>) -> Self::Output {
        Self::Output::new(
            self.xcoord.hull_with(&other.xcoord),
            self.ycoord.hull_with(&other.ycoord),
        )
    }
}

impl<T1, T2> Intersect<Point<T1, T2>> for Point<T1, T2>
where
    T1: Intersect<T1>,
    T2: Intersect<T2>,
{
    type Output = Point<T1::Output, T2::Output>;

    /// Component-wise intersection of two points (when coordinates are intervals):
    ///
    /// $$\text{intersect}(A,B) = (\max(A_x,B_x)..\min(A_x,B_x),\; \max(A_y,B_y)..\min(A_y,B_y))$$
    #[inline]
    fn intersect_with(&self, other: &Point<T1, T2>) -> Self::Output {
        Self::Output::new(
            self.xcoord.intersect_with(&other.xcoord),
            self.ycoord.intersect_with(&other.ycoord),
        )
    }
}

impl<T1, T2, Alpha> Enlarge<Alpha> for Point<T1, T2>
where
    T1: Enlarge<Alpha, Output = Interval<T1>> + Copy,
    T2: Enlarge<Alpha, Output = Interval<T2>> + Copy,
    Alpha: Copy,
{
    type Output = Point<Interval<T1>, Interval<T2>>;

    /// Enlarges a point to a rectangle: $x \to \[x-\alpha,\; x+\alpha\]$, $y \to \[y-\alpha,\; y+\alpha\]$
    fn enlarge_with(&self, alpha: Alpha) -> Self::Output {
        Self::Output::new(
            self.xcoord.enlarge_with(alpha),
            self.ycoord.enlarge_with(alpha),
        )
    }
}

// Macro implementations for arithmetic operations
macro_rules! forward_xf_xf_binop {
    (impl $imp:ident, $method:ident, $output:ty) => {
        impl<'a, 'b, T1: Clone + Num, T2: Clone + Num> $imp<&'b Vector2<T1, T2>>
            for &'a Point<T1, T2>
        {
            type Output = $output;

            #[inline]
            fn $method(self, other: &Vector2<T1, T2>) -> Self::Output {
                self.clone().$method(other.clone())
            }
        }
    };
}

macro_rules! forward_xf_val_binop {
    (impl $imp:ident, $method:ident, $output:ty) => {
        impl<'a, T1: Clone + Num, T2: Clone + Num> $imp<Vector2<T1, T2>> for &'a Point<T1, T2> {
            type Output = $output;

            #[inline]
            fn $method(self, other: Vector2<T1, T2>) -> Self::Output {
                self.clone().$method(other)
            }
        }
    };
}

macro_rules! forward_val_xf_binop {
    (impl $imp:ident, $method:ident, $output:ty) => {
        impl<'a, T1: Clone + Num, T2: Clone + Num> $imp<&'a Vector2<T1, T2>> for Point<T1, T2> {
            type Output = $output;

            #[inline]
            fn $method(self, other: &Vector2<T1, T2>) -> Self::Output {
                self.$method(other.clone())
            }
        }
    };
}

macro_rules! forward_all_binop {
    (impl $imp:ident, $method:ident, $output:ty) => {
        forward_xf_xf_binop!(impl $imp, $method, $output);
        forward_xf_val_binop!(impl $imp, $method, $output);
        forward_val_xf_binop!(impl $imp, $method, $output);
    };
}

forward_all_binop!(impl Add, add, Point<T1, T2>);

impl<T1: Clone + Num, T2: Clone + Num> Add<Vector2<T1, T2>> for Point<T1, T2> {
    type Output = Self;

    /// Translate a point by a vector
    ///
    /// $$P' = (x + v_x,\; y + v_y)$$
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// use physdes::vector2::Vector2;
    ///
    /// assert_eq!(Point::new(3, 4) + Vector2::new(5, 3), Point::new(8, 7));
    /// assert_eq!(Point::new(3, 4) + Vector2::new(-5, -3), Point::new(-2, 1));
    /// assert_eq!(Point::new(3, 4) + Vector2::new(5, -3), Point::new(8, 1));
    /// assert_eq!(Point::new(3, 4) + Vector2::new(-5, 3), Point::new(-2, 7));
    /// assert_eq!(Point::new(3, 4) + Vector2::new(0, 0), Point::new(3, 4));
    /// assert_eq!(Point::new(3, 4) + Vector2::new(0, 5), Point::new(3, 9));
    /// ```
    #[inline]
    fn add(self, other: Vector2<T1, T2>) -> Self::Output {
        Self::Output::new(self.xcoord + other.x_, self.ycoord + other.y_)
    }
}

forward_all_binop!(impl Sub, sub, Point<T1, T2>);

impl<T1: Clone + Num, T2: Clone + Num> Sub<Vector2<T1, T2>> for Point<T1, T2> {
    type Output = Self;

    /// Translate a point by a vector (subtraction)
    ///
    /// $$P' = (x - v_x,\; y - v_y)$$
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// use physdes::vector2::Vector2;
    /// assert_eq!(Point::new(3, 4) - Vector2::new(5, 3), Point::new(-2, 1));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(-5, -3), Point::new(8, 7));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(5, -3), Point::new(-2, 7));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(-5, 3), Point::new(8, 1));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(0, 0), Point::new(3, 4));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(0, 5), Point::new(3, -1));
    /// assert_eq!(Point::new(3, 4) - Vector2::new(5, 0), Point::new(-2, 4));
    /// ```
    #[inline]
    fn sub(self, other: Vector2<T1, T2>) -> Self::Output {
        Self::Output::new(self.xcoord - other.x_, self.ycoord - other.y_)
    }
}

// Macro implementations for point-to-point subtraction
impl<T1: Clone + Num, T2: Clone + Num> Sub for Point<T1, T2> {
    type Output = Vector2<T1, T2>;

    /// Calculate displacement vector between two points
    ///
    /// $$\vec{d} = (x_1 - x_2,\; y_1 - y_2)$$
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    /// use physdes::vector2::Vector2;
    ///
    /// assert_eq!(Point::new(3, 4) - Point::new(5, 3), Vector2::new(-2, 1));
    /// assert_eq!(Point::new(3, 4) - Point::new(-5, -3), Vector2::new(8, 7));
    /// assert_eq!(Point::new(3, 4) - Point::new(5, -3), Vector2::new(-2, 7));
    /// assert_eq!(Point::new(3, 4) - Point::new(-5, 3), Vector2::new(8, 1));
    /// assert_eq!(Point::new(3, 4) - Point::new(0, 0), Vector2::new(3, 4));
    /// ```
    #[inline]
    fn sub(self, other: Self) -> Self::Output {
        Self::Output::new(self.xcoord - other.xcoord, self.ycoord - other.ycoord)
    }
}

// Assignment operations

/// Translates the point by adding a vector to its coordinates
///
/// $$P \mathrel{+}= (v_x, v_y) \implies (x + v_x,\; y + v_y)$$
impl<T1: Clone + Num + AddAssign, T2: Clone + Num + AddAssign> AddAssign<Vector2<T1, T2>>
    for Point<T1, T2>
{
    #[inline]
    fn add_assign(&mut self, other: Vector2<T1, T2>) {
        self.xcoord += other.x_;
        self.ycoord += other.y_;
    }
}

/// Translates the point by subtracting a vector from its coordinates
///
/// $$P \mathrel{-}= (v_x, v_y) \implies (x - v_x,\; y - v_y)$$
impl<T1: Clone + Num + SubAssign, T2: Clone + Num + SubAssign> SubAssign<Vector2<T1, T2>>
    for Point<T1, T2>
{
    #[inline]
    fn sub_assign(&mut self, other: Vector2<T1, T2>) {
        self.xcoord -= other.x_;
        self.ycoord -= other.y_;
    }
}

/// Translates the point by adding a vector reference to its coordinates
impl<'a, T1: Clone + Num + AddAssign, T2: Clone + Num + AddAssign> AddAssign<&'a Vector2<T1, T2>>
    for Point<T1, T2>
{
    #[inline]
    fn add_assign(&mut self, other: &'a Vector2<T1, T2>) {
        self.xcoord += other.x_.clone();
        self.ycoord += other.y_.clone();
    }
}

/// Translates the point by subtracting a vector reference from its coordinates
impl<'a, T1: Clone + Num + SubAssign, T2: Clone + Num + SubAssign> SubAssign<&'a Vector2<T1, T2>>
    for Point<T1, T2>
{
    #[inline]
    fn sub_assign(&mut self, other: &'a Vector2<T1, T2>) {
        self.xcoord -= other.x_.clone();
        self.ycoord -= other.y_.clone();
    }
}

// Negation
impl<T1: Clone + Num + Neg<Output = T1>, T2: Clone + Num + Neg<Output = T2>> Neg for Point<T1, T2> {
    type Output = Self;

    /// Negate a Point
    ///
    /// $$-P = (-x,\; -y)$$
    ///
    /// # Examples
    ///
    /// ```
    /// use physdes::point::Point;
    ///
    /// assert_eq!(-Point::new(3, 4), Point::new(-3, -4));
    /// assert_eq!(-Point::new(0, 0), Point::new(0, 0));
    /// ```
    #[inline]
    fn neg(self) -> Self::Output {
        Self::Output::new(-self.xcoord, -self.ycoord)
    }
}

impl<T1: Clone + Num + Neg<Output = T1>, T2: Clone + Num + Neg<Output = T2>> Neg
    for &Point<T1, T2>
{
    type Output = Point<T1, T2>;

    #[inline]
    fn neg(self) -> Self::Output {
        -self.clone()
    }
}

impl Point<Interval<i32>, Interval<i32>> {
    /// Returns the point on this rectangle that is nearest to `other`.
    /// Clips each coordinate to the interval bounds:
    ///
    /// $$x' = \text{clip}(x,\; lb_x,\; ub_x), \quad y' = \text{clip}(y,\; lb_y,\; ub_y)$$
    pub fn nearest_to(&self, other: &Point<i32, i32>) -> Point<i32, i32> {
        Point::new(
            self.xcoord.lb.max(other.xcoord.min(self.xcoord.ub)),
            self.ycoord.lb.max(other.ycoord.min(self.ycoord.ub)),
        )
    }

    /// Checks if this rectangle blocks the path represented by `other` rectangle.
    /// A rectangle `self` blocks `other` if:
    ///   self.x contains other.x AND other.y contains self.y
    ///   OR
    ///   self.y contains other.y AND other.x contains self.x
    /// This matches the Python `blocks` method semantics and is distinct from
    /// simple rectangle overlap — it catches paths that must cross the keepout
    /// regardless of L-shape choice.
    pub fn blocks(&self, other: &Self) -> bool {
        let x_contain = self.xcoord.lb <= other.xcoord.lb && self.xcoord.ub >= other.xcoord.ub;
        let y_contain = self.ycoord.lb <= other.ycoord.lb && self.ycoord.ub >= other.ycoord.ub;
        let other_x_contain =
            other.xcoord.lb <= self.xcoord.lb && other.xcoord.ub >= self.xcoord.ub;
        let other_y_contain =
            other.ycoord.lb <= self.ycoord.lb && other.ycoord.ub >= self.ycoord.ub;
        (x_contain && other_y_contain) || (y_contain && other_x_contain)
    }
}

/// Scalar-point geometry: a point is its own center/corners and has measure 1.
impl Point<i32, i32> {
    /// A point is its own nearest point.
    #[inline]
    pub fn nearest_to(&self, _other: &Point<i32, i32>) -> Point<i32, i32> {
        *self
    }

    /// Rotation used by `ManhattanArc`:
    /// $(x - y,\; x + y)$.
    #[inline]
    pub fn rotates(&self) -> Self {
        Point::new(self.xcoord - self.ycoord, self.xcoord + self.ycoord)
    }

    /// Inverse rotation: $((x + y) / 2,\; (-x + y) / 2)$.
    #[inline]
    pub fn inv_rotates(&self) -> Self {
        Point::new(
            (self.xcoord + self.ycoord) / 2,
            (-self.xcoord + self.ycoord) / 2,
        )
    }
}

/// Three-dimensional point rotation used by the 3D global router.
impl Point<Point<i32, i32>, i32> {
    /// Rotates a 3D point, mirroring the C++ nested rotation.
    pub fn rotates(&self) -> Self {
        let pt = self.xcoord.rotates();
        let pt2 = Point::new(pt.ycoord, self.ycoord).rotates();
        let pt3 = Point::new(pt.xcoord, pt2.ycoord).rotates();
        Point::new(Point::new(pt3.xcoord, pt2.xcoord), pt3.ycoord)
    }

    /// Inverse of [`Point::rotates`] for a 3D point.
    pub fn inv_rotates(&self) -> Self {
        let pt = Point::new(self.xcoord.xcoord, self.ycoord).inv_rotates();
        let pt2 = Point::new(self.xcoord.ycoord, pt.ycoord).inv_rotates();
        let pt3 = Point::new(pt.xcoord, pt2.xcoord).inv_rotates();
        Point::new(Point::new(pt3.xcoord, pt3.ycoord), pt2.ycoord)
    }
}

/// 3D keepout box: component-wise nearest point and blocking test.
impl Point<Point<Interval<i32>, Interval<i32>>, Interval<i32>> {
    /// Returns the point in this 3D box nearest to `other`.
    pub fn nearest_to(&self, other: &Point<Point<i32, i32>, i32>) -> Point<Point<i32, i32>, i32> {
        Point::new(
            self.xcoord.nearest_to(&other.xcoord),
            self.ycoord.nearest_to(other.ycoord),
        )
    }

    /// Checks whether this 3D box blocks the path represented by `other`.
    ///
    /// Same componentwise `contain` expression as the 2D rectangle version.
    pub fn blocks(&self, other: &Self) -> bool {
        use crate::generic::Contain;
        let x_contain = self.xcoord.contains(&other.xcoord);
        let y_contain = self.ycoord.contains(&other.ycoord);
        let other_x_contain = other.xcoord.contains(&self.xcoord);
        let other_y_contain = other.ycoord.contains(&self.ycoord);
        (x_contain && other_y_contain) || (y_contain && other_x_contain)
    }
}

/// Component-wise centers, corners, and measure for arbitrary point shapes.
impl<T1: crate::generic::Center, T2: crate::generic::Center> Point<T1, T2> {
    /// Returns the component-wise center.
    #[inline]
    pub fn get_center(&self) -> Point<T1::Output, T2::Output> {
        Point::new(self.xcoord.get_center(), self.ycoord.get_center())
    }
}

impl<T1: crate::generic::LowerCorner, T2: crate::generic::LowerCorner> Point<T1, T2> {
    /// Returns the component-wise lower corner.
    #[inline]
    pub fn lower_corner(&self) -> Point<T1::Output, T2::Output> {
        Point::new(self.xcoord.lower_corner(), self.ycoord.lower_corner())
    }
}

impl<T1: crate::generic::UpperCorner, T2: crate::generic::UpperCorner> Point<T1, T2> {
    /// Returns the component-wise upper corner.
    #[inline]
    pub fn upper_corner(&self) -> Point<T1::Output, T2::Output> {
        Point::new(self.xcoord.upper_corner(), self.ycoord.upper_corner())
    }
}

impl<T1: crate::generic::Measure, T2: crate::generic::Measure> Point<T1, T2>
where
    T1::Output: std::ops::Mul<T2::Output>,
{
    /// Returns the product of the component measures (area for a rectangle).
    #[inline]
    pub fn measure(&self) -> <T1::Output as std::ops::Mul<T2::Output>>::Output {
        self.xcoord.measure() * self.ycoord.measure()
    }
}

#[cfg(test)]
pub fn hash<T: hash::Hash>(item: &T) -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = <RandomState as BuildHasher>::Hasher::new();
    item.hash(&mut hasher);
    hasher.finish()
}
#[cfg(test)]
mod test {
    #![allow(non_upper_case_globals)]

    use super::*;
    use crate::generic::{Contain, Overlap};
    use crate::interval::Interval;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    pub const _0_0p: Point<i32, i32> = Point {
        xcoord: 0,
        ycoord: 0,
    };
    pub const _1_0p: Point<i32, i32> = Point {
        xcoord: 1,
        ycoord: 0,
    };
    pub const _1_1p: Point<i32, i32> = Point {
        xcoord: 1,
        ycoord: 1,
    };
    pub const _0_1p: Point<i32, i32> = Point {
        xcoord: 0,
        ycoord: 1,
    };
    pub const _neg1_1p: Point<i32, i32> = Point {
        xcoord: -1,
        ycoord: 1,
    };
    pub const _4_2p: Point<i32, i32> = Point {
        xcoord: 4,
        ycoord: 2,
    };

    fn hash<T: Hash>(item: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn test_construction_and_accessors() {
        let p1 = Point::new(1, 2);
        assert_eq!(p1.xcoord(), &1);
        assert_eq!(p1.ycoord(), &2);
    }

    #[test]
    fn test_comparison() {
        let p1 = Point::new(1, 2);
        let p2 = Point::new(1, 2);
        let p3 = Point::new(2, 3);

        assert_eq!(p1, p2);
        assert_ne!(p1, p3);
        assert!(p1 < p3);
    }

    #[test]
    fn test_arithmetic_operators() {
        let p1 = Point::new(1, 2);
        let v = Vector2::new(1, 1);
        let p4 = p1 + v;
        assert_eq!(p4, Point::new(2, 3));

        let mut p5 = p4;
        p5 -= v;
        assert_eq!(p5, p1);

        let p6 = p4 - v;
        assert_eq!(p6, p1);
    }

    #[test]
    fn test_flip() {
        let p1 = Point::new(1, 2);
        let p_flipped = p1.flip_xy();
        assert_eq!(p_flipped, Point::new(2, 1));

        let p_flipped_y = p1.flip_y();
        assert_eq!(p_flipped_y, Point::new(-1, 2));
    }

    #[test]
    fn test_overlaps_contains_intersects_hull() {
        let p_interval1 = Point::new(Interval::new(0, 2), Interval::new(0, 2));
        let p_interval2 = Point::new(Interval::new(1, 3), Interval::new(1, 3));
        let p_interval3 = Point::new(Interval::new(3, 4), Interval::new(3, 4));

        assert!(p_interval1.overlaps(&p_interval2));
        assert!(!p_interval1.overlaps(&p_interval3));

        assert!(p_interval1.contains(&Point::new(1, 1)));
        assert!(!p_interval1.contains(&Point::new(3, 3)));

        let intersection = p_interval1.intersect_with(&p_interval2);
        assert_eq!(intersection.xcoord, Interval::new(1, 2));
        assert_eq!(intersection.ycoord, Interval::new(1, 2));

        let hull = p_interval1.hull_with(&p_interval2);
        assert_eq!(hull.xcoord, Interval::new(0, 3));
        assert_eq!(hull.ycoord, Interval::new(0, 3));
    }

    #[test]
    fn test_min_distance() {
        let p_interval1 = Point::new(Interval::new(0, 2), Interval::new(0, 2));
        let p_interval2 = Point::new(Interval::new(4, 5), Interval::new(4, 5));

        let dist = p_interval1.min_dist_with(&p_interval2);
        assert_eq!(dist, 4);
    }

    #[test]
    fn test_consts() {
        // check our constants are what Point::new creates
        fn test(pt: Point<i32, i32>, x_val: i32, y_val: i32) {
            assert_eq!(pt, Point::new(x_val, y_val));
        }
        test(_0_0p, 0, 0);
        test(_1_0p, 1, 0);
        test(_1_1p, 1, 1);
        test(_neg1_1p, -1, 1);
    }

    #[test]
    fn test_hash() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        let pt_c = Point::new(0i32, 1i32);
        assert!(hash(&pt_a) != hash(&pt_b));
        assert!(hash(&pt_b) != hash(&pt_c));
        assert!(hash(&pt_c) != hash(&pt_a));
    }

    #[test]
    fn test_overlap() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        assert!(!pt_a.overlaps(&pt_b));
    }

    #[test]
    fn test_contain() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        assert!(!pt_a.contains(&pt_b));
    }

    #[test]
    fn test_min_dist_with() {
        let pt_a = Point::new(3i32, 5i32);
        let pt_b = Point::new(6i32, 4i32);
        assert_eq!(pt_a.min_dist_with(&pt_b), 4);
    }

    #[test]
    fn test_add() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        let vec = Vector2::new(5i32, 6i32);
        assert_eq!(pt_a, pt_a + vec - vec);
        assert_eq!(pt_b, pt_b - vec + vec);
    }

    #[test]
    fn test_sub() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        let vec = Vector2::new(5i32, 6i32);
        assert_eq!(pt_a, pt_a - vec + vec);
        assert_eq!(pt_b, pt_b + vec - vec);
    }

    #[test]
    fn test_neg() {
        let pt_a = Point::new(0i32, 0i32);
        let pt_b = Point::new(1i32, 0i32);
        let pt_c = Point::new(0i32, 1i32);
        assert_eq!(pt_a, -(-pt_a));
        assert_eq!(pt_b, -(-pt_b));
        assert_eq!(pt_c, -(-pt_c));
    }

    #[test]
    fn test_add_assign() {
        let mut pt_a = Point::new(1i32, 0i32);
        let pt_b = Point::new(6i32, 6i32);
        let vec = Vector2::new(5i32, 6i32);
        pt_a += vec;
        assert_eq!(pt_a, pt_b);
    }

    #[test]
    fn test_sub_assign() {
        let mut pt_a = Point::new(1i32, 0i32);
        let pt_b = Point::new(-4i32, -6i32);
        let vec = Vector2::new(5i32, 6i32);
        pt_a -= vec;
        assert_eq!(pt_a, pt_b);
    }

    #[test]
    fn test_neg_assign() {
        let mut pt_a = Point::new(1i32, 0i32);
        let pt_b = Point::new(-1i32, 0i32);
        let pt_c = Point::new(1i32, 0i32);
        pt_a = -pt_a;
        assert_eq!(pt_a, pt_b);
        pt_a = -pt_a;
        assert_eq!(pt_a, pt_c);
    }

    #[test]
    fn test_point() {
        let pt_a = Point::new(4, 8);
        let pt_b = Point::new(5, 6);
        assert!(pt_a < pt_b);
        assert!(pt_a <= pt_b);
        assert_ne!(pt_b, pt_a);
    }

    #[test]
    fn test_point2() {
        let pt_a = Point::new(3, 4);
        let rect = Point::new(Interval::new(3, 4), Interval::new(5, 6)); // Rectangle
        assert!(!rect.contains(&pt_a));
        assert!(rect.contains(&Point::new(4, 5)));
        assert!(!rect.overlaps(&pt_a));
        assert!(rect.overlaps(&Point::new(4, 5)));
        assert!(rect.overlaps(&Point::new(4, 6)));
    }

    #[test]
    fn test_transform() {
        let mut pt_a = Point::new(3, 5);
        let vec_b = Vector2::new(5, 7);
        assert_eq!(pt_a + vec_b, Point::new(8, 12));
        assert_eq!(pt_a - vec_b, Point::new(-2, -2));
        pt_a += vec_b;
        assert_eq!(pt_a, Point::new(8, 12));
        pt_a -= vec_b;
        assert_eq!(pt_a, Point::new(3, 5));
        assert_eq!(pt_a.flip_xy(), Point::new(5, 3));
    }

    #[test]
    fn test_displacement() {
        let pt_a = Point::new(3, 5);
        let pt_b = Point::new(5, 7);
        let pt_c = Point::new(7, 8);
        assert_eq!(pt_a.displace(&pt_b), Vector2::new(-2, -2));
        assert_eq!(pt_a.displace(&pt_c), Vector2::new(-4, -3));
        assert_eq!(pt_b.displace(&pt_c), Vector2::new(-2, -1));
    }

    #[test]
    fn test_enlarge() {
        let pt_a = Point::new(3, 5);
        let pt_b: Point<Interval<i32>, Interval<i32>> = pt_a.enlarge_with(2);
        assert_eq!(pt_b, Point::new(Interval::new(1, 5), Interval::new(3, 7)));
    }

    #[test]
    fn test_displace_more_cases() {
        let pt_a = Point::new(0, 0);
        let pt_b = Point::new(3, 4);
        assert_eq!(pt_a.displace(&pt_b), Vector2::new(-3, -4));
        let pt_c = Point::new(-3, -4);
        assert_eq!(pt_a.displace(&pt_c), Vector2::new(3, 4));
    }

    #[test]
    fn test_hull_more_cases() {
        let pt_a = Point::new(0, 0);
        let pt_b = Point::new(3, 4);
        assert_eq!(
            pt_a.hull_with(&pt_b),
            Point::new(Interval::new(0, 3), Interval::new(0, 4))
        );
        let pt_c = Point::new(-3, -4);
        assert_eq!(
            pt_a.hull_with(&pt_c),
            Point::new(Interval::new(-3, 0), Interval::new(-4, 0))
        );
    }

    #[test]
    fn test_intersect_with_more_cases() {
        let p1 = Point::new(Interval::new(0, 5), Interval::new(0, 5));
        let p2 = Point::new(Interval::new(3, 8), Interval::new(3, 8));
        assert_eq!(
            p1.intersect_with(&p2),
            Point::new(Interval::new(3, 5), Interval::new(3, 5))
        );

        let p3 = Point::new(Interval::new(6, 8), Interval::new(6, 8));
        assert!(p1.intersect_with(&p3).xcoord.is_invalid());
        assert!(p1.intersect_with(&p3).ycoord.is_invalid());
    }

    #[test]
    fn test_overlaps_more_cases() {
        let p1 = Point::new(Interval::new(0, 5), Interval::new(0, 5));
        let p2 = Point::new(Interval::new(5, 8), Interval::new(5, 8));
        assert!(p1.overlaps(&p2));

        let p3 = Point::new(Interval::new(6, 8), Interval::new(6, 8));
        assert!(!p1.overlaps(&p3));
    }

    #[test]
    fn test_contains_more_cases() {
        let p1 = Point::new(Interval::new(0, 10), Interval::new(0, 10));
        let p2 = Point::new(Interval::new(3, 8), Interval::new(3, 8));
        assert!(p1.contains(&p2));

        let p3 = Point::new(Interval::new(3, 12), Interval::new(3, 8));
        assert!(!p1.contains(&p3));
    }

    #[test]
    fn test_hull() {
        let pt_a = Point::new(3, 5);
        let pt_b = Point::new(5, 7);
        assert_eq!(
            pt_a.hull_with(&pt_b),
            Point::new(Interval::new(3, 5), Interval::new(5, 7))
        );
    }

    #[test]
    fn test_min_dist_with2() {
        let pt_a = Point::new(3, 5);
        let pt_b = Point::new(5, 7);
        assert_eq!(pt_a.min_dist_with(&pt_b), 4);
    }

    #[test]
    #[allow(clippy::op_ref, clippy::clone_on_copy)]
    fn test_ref_operators() {
        let pt = Point::new(1, 2);
        let vec = Vector2::new(3, 4);

        assert_eq!(&pt + &vec, Point::new(4, 6));
        assert_eq!(&pt - &vec, Point::new(-2, -2));
        assert_eq!(&pt + vec.clone(), Point::new(4, 6));
        assert_eq!(&pt - vec.clone(), Point::new(-2, -2));
        assert_eq!(pt.clone() + &vec, Point::new(4, 6));
        assert_eq!(pt.clone() - &vec, Point::new(-2, -2));
    }

    #[test]
    fn test_display() {
        let pt1 = Point::new(1, 2);
        assert_eq!(format!("{}", pt1), "(1, 2)");
    }

    #[test]
    fn test_displace_more() {
        let pt_a = Point::new(3, 5);
        let pt_b = Point::new(-5, 7);
        let pt_c = Point::new(7, -8);
        assert_eq!(pt_a.displace(&pt_b), Vector2::new(8, -2));
        assert_eq!(pt_a.displace(&pt_c), Vector2::new(-4, 13));
        assert_eq!(pt_b.displace(&pt_c), Vector2::new(-12, 15));
    }

    #[test]
    fn test_hull_more() {
        let pt_a = Point::new(3, 5);
        let pt_b = Point::new(5, 7);
        let pt_c = Point::new(-1, 9);
        assert_eq!(
            pt_a.hull_with(&pt_b),
            Point::new(Interval::new(3, 5), Interval::new(5, 7))
        );
        assert_eq!(
            pt_a.hull_with(&pt_c),
            Point::new(Interval::new(-1, 3), Interval::new(5, 9))
        );
    }

    #[test]
    fn test_intersect_with() {
        let p1 = Point::new(Interval::new(0, 5), Interval::new(0, 5));
        let p2 = Point::new(Interval::new(3, 8), Interval::new(3, 8));
        let p3 = Point::new(Interval::new(10, 12), Interval::new(10, 12));

        assert_eq!(
            p1.intersect_with(&p2),
            Point::new(Interval::new(3, 5), Interval::new(3, 5))
        );
        assert_eq!(
            p1.intersect_with(&p3),
            Point::new(Interval::new(10, 5), Interval::new(10, 5))
        );
    }

    #[test]
    fn test_overlaps_more() {
        let p1 = Point::new(Interval::new(0, 5), Interval::new(0, 5));
        let p2 = Point::new(Interval::new(3, 8), Interval::new(3, 8));
        let p3 = Point::new(Interval::new(6, 8), Interval::new(6, 8));

        assert!(p1.overlaps(&p2));
        assert!(!p1.overlaps(&p3));
    }

    #[test]
    fn test_contains_more() {
        let p1 = Point::new(Interval::new(0, 10), Interval::new(0, 10));
        let p2 = Point::new(Interval::new(3, 8), Interval::new(3, 8));
        let p3 = Point::new(Interval::new(6, 12), Interval::new(6, 12));

        assert!(p1.contains(&p2));
        assert!(!p1.contains(&p3));
    }

    #[test]
    fn test_xcoord_mut() {
        let mut pt = Point::new(1, 2);
        *pt.xcoord_mut() = 5;
        assert_eq!(pt.xcoord, 5);
    }

    #[test]
    fn test_ycoord_mut() {
        let mut pt = Point::new(1, 2);
        *pt.ycoord_mut() = 7;
        assert_eq!(pt.ycoord, 7);
    }

    #[test]
    fn test_neg_ref() {
        let pt = Point::new(1, 2);
        assert_eq!(-&pt, Point::new(-1, -2));

        let pt2 = Point::new(-3, 4);
        assert_eq!(-&pt2, Point::new(3, -4));
    }

    #[test]
    fn test_add_assign_ref() {
        let mut pt = Point::new(1, 2);
        let vec = Vector2::new(3, 4);
        pt += &vec;
        assert_eq!(pt, Point::new(4, 6));

        pt -= &vec;
        assert_eq!(pt, Point::new(1, 2));
    }
}

#[cfg(test)]
mod scalar_geometry_tests {
    use super::*;
    use crate::interval::Interval;

    #[test]
    fn test_point_rotates_roundtrip() {
        let p = Point::new(3, 4);
        assert_eq!(p.rotates(), Point::new(-1, 7));
        assert_eq!(Point::new(-1, 9).inv_rotates(), Point::new(4, 5));
        assert_eq!(p.rotates().inv_rotates(), p);
    }

    #[test]
    fn test_point_3d_rotates_roundtrip() {
        let p = Point::new(Point::new(3, 8), 4);
        assert_eq!(p.rotates().inv_rotates(), p);
    }

    #[test]
    fn test_point_measure_center_corners() {
        let p = Point::new(3, 4);
        assert_eq!(p.measure(), 1);
        assert_eq!(p.get_center(), p);
        assert_eq!(p.lower_corner(), p);
        assert_eq!(p.upper_corner(), p);

        let rect = Point::new(Interval::new(3, 7), Interval::new(5, 6));
        assert_eq!(rect.measure(), 4);
        assert_eq!(rect.get_center(), Point::new(5, 5));
        assert_eq!(rect.lower_corner(), Point::new(3, 5));
        assert_eq!(rect.upper_corner(), Point::new(7, 6));
    }

    #[test]
    fn test_point_nearest_to() {
        let p = Point::new(3, 4);
        let q = Point::new(5, 6);
        assert_eq!(p.nearest_to(&q), p);

        let rect = Point::new(Interval::new(3, 4), Interval::new(5, 6));
        assert_eq!(rect.nearest_to(&p), Point::new(3, 5));
        assert_eq!(rect.nearest_to(&q), Point::new(4, 6));
    }
}
