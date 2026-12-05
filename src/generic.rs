/// Trait for checking whether two values overlap.
///
/// # Examples
///
/// ```
/// use physdes::generic::Overlap;
///
/// let a: i32 = 42;
/// let b: i32 = 42;
/// assert!(a.overlaps(&b));
///
/// let a: i32 = 42;
/// let b: i32 = 24;
/// assert!(!a.overlaps(&b));
/// ```
pub trait Overlap<T> {
    fn overlaps(&self, other: &T) -> bool;
}

/// Checks if two `i32` values are equal.
///
/// Two scalars "overlap" iff they are equal: $a \cap b \iff a = b$
///
/// # Examples
///
/// ```
/// use physdes::generic::Overlap;
///
/// let a: i32 = 42;
/// let b: i32 = 42;
/// assert!(a.overlaps(&b));
///
/// let a: i32 = 42;
/// let b: i32 = 24;
/// assert!(!a.overlaps(&b));
/// ```
impl Overlap<i32> for i32 {
    /// Checks if two `i32` values are equal.
    ///
    /// Two scalars "overlap" iff they are equal: $a \cap b \iff a = b$
    #[inline]
    fn overlaps(&self, other: &i32) -> bool {
        self == other
    }
}

/// Trait for checking if one value contains another.
///
/// # Examples
///
/// ```
/// use physdes::generic::Contain;
///
/// let a: i32 = 42;
/// let b: i32 = 42;
/// assert!(a.contains(&b));
///
/// let a: i32 = 42;
/// let b: i32 = 24;
/// assert!(!a.contains(&b));
/// ```
pub trait Contain<T> {
    fn contains(&self, other: &T) -> bool;
}

/// `Contain` implementation for `i32`: returns true when values are equal.
///
/// Scalar $a$ "contains" $b$ iff $a = b$.
///
/// # Examples
///
/// ```
/// use physdes::generic::Contain;
///
/// let a: i32 = 42;
/// let b: i32 = 42;
/// assert!(a.contains(&b));
///
/// let a: i32 = 42;
/// let b: i32 = 24;
/// assert!(!a.contains(&b));
/// ```
impl Contain<i32> for i32 {
    /// Checks if the current `i32` value equals the provided value.
    ///
    /// Scalar $a$ "contains" $b$ iff $a = b$.
    #[inline]
    fn contains(&self, other: &i32) -> bool {
        self == other
    }
}

/// Trait for calculating the minimum distance between two values.
///
/// # Examples
///
/// ```
/// use physdes::generic::MinDist;
///
/// let a: i32 = 10;
/// let b: i32 = 5;
/// let distance = a.min_dist_with(&b);
/// assert_eq!(distance, 5);
/// ```
pub trait MinDist<T> {
    /// Calculates the minimum distance between the current value and the provided value.
    ///
    /// # Arguments
    /// * `other` - A reference to the other value to compare against.
    ///
    /// # Returns
    /// The minimum distance between the current value and the provided value, as a `u32`.
    fn min_dist_with(&self, other: &T) -> u32;
}

/// Computes the absolute difference between two `i32` values.
///
/// $$d = |a - b|$$
///
/// # Examples
///
/// ```
/// use physdes::generic::MinDist;
///
/// let a: i32 = 10;
/// let b: i32 = 5;
/// let distance = a.min_dist_with(&b);
/// assert_eq!(distance, 5);
/// ```
impl MinDist<i32> for i32 {
    /// Minimum distance between two scalars is the absolute difference:
    ///
    /// $$d = |a - b|$$
    #[inline]
    fn min_dist_with(&self, other: &i32) -> u32 {
        (self - other).unsigned_abs()
    }
}

/// Trait for computing the displacement between two values.
///
/// # Examples
///
/// ```
/// use physdes::generic::Displacement;
///
/// let a: i32 = 10;
/// let b: i32 = 5;
/// let displacement = a.displace(&b);
/// assert_eq!(displacement, 5);
/// ```
pub trait Displacement<T: ?Sized> {
    type Output;

    /// Displace the current value by the provided `other` value.
    fn displace(&self, other: &T) -> Self::Output;
}

/// Computes the displacement (difference) between two `i32` values: `self - other`.
///
/// $$d = a - b$$
///
/// # Examples
///
/// ```
/// use physdes::generic::Displacement;
///
/// let a: i32 = 10;
/// let b: i32 = 5;
/// let displacement = a.displace(&b);
/// assert_eq!(displacement, 5);
/// ```
impl Displacement<i32> for i32 {
    type Output = i32;

    /// Displacement (difference) between two scalars:
    ///
    /// $$d = a - b$$
    #[inline]
    fn displace(&self, other: &i32) -> Self::Output {
        self - other
    }
}

/// Returns the absolute (non-negative) value of the input.
///
/// Unlike `std::abs`, this works for any type supporting comparison against
/// zero and unary negation.
#[inline]
pub fn my_abs<T: PartialOrd + Default + std::ops::Neg<Output = T>>(value: T) -> T {
    if value < T::default() {
        -value
    } else {
        value
    }
}

/// Checks whether two values overlap.
///
/// $$A \cap B \neq \varnothing$$
#[inline]
pub fn overlap<U1: Overlap<U2>, U2>(lhs: &U1, rhs: &U2) -> bool {
    lhs.overlaps(rhs)
}

/// Checks whether `lhs` contains `rhs`.
///
/// $$B \subseteq A$$
#[inline]
pub fn contain<U1: Contain<U2>, U2>(lhs: &U1, rhs: &U2) -> bool {
    lhs.contains(rhs)
}

/// Computes the intersection of two values.
#[inline]
pub fn intersection<U1: crate::interval::Intersect<U2>, U2>(lhs: &U1, rhs: &U2) -> U1::Output {
    lhs.intersect_with(rhs)
}

/// Computes the minimum distance between two values.
#[inline]
pub fn min_dist<U1: MinDist<U2>, U2>(lhs: &U1, rhs: &U2) -> u32 {
    lhs.min_dist_with(rhs)
}

/// Trait for computing distance while allowing the operands to shrink.
///
/// This mirrors the C++ `min_dist_change` family: when the operands are
/// disjoint, the interval collapses to its nearest endpoint (or intersection)
/// and the remaining gap is returned.
pub trait MinDistChange<T: ?Sized> {
    fn min_dist_change_with(&mut self, other: &mut T) -> u32;
}

/// Scalar `min_dist_change`: the absolute difference.
impl MinDistChange<i32> for i32 {
    #[inline]
    fn min_dist_change_with(&mut self, other: &mut i32) -> u32 {
        (*self - *other).unsigned_abs()
    }
}

/// Interval `min_dist_change` between two intervals.
impl<T> MinDistChange<crate::interval::Interval<T>> for crate::interval::Interval<T>
where
    T: Copy + PartialOrd + std::ops::Sub<Output = T> + num_traits::ToPrimitive,
{
    fn min_dist_change_with(&mut self, other: &mut crate::interval::Interval<T>) -> u32 {
        if self.ub < other.lb {
            self.lb = self.ub;
            other.ub = other.lb;
            (other.lb - self.ub).to_u32().unwrap_or(0)
        } else if other.ub < self.lb {
            self.ub = self.lb;
            other.lb = other.ub;
            (self.lb - other.ub).to_u32().unwrap_or(0)
        } else {
            let intersect = crate::interval::Interval::new(
                if self.lb > other.lb {
                    self.lb
                } else {
                    other.lb
                },
                if self.ub < other.ub {
                    self.ub
                } else {
                    other.ub
                },
            );
            *self = intersect;
            *other = intersect;
            0
        }
    }
}

/// Interval `min_dist_change` against a scalar.
impl<T> MinDistChange<T> for crate::interval::Interval<T>
where
    T: Copy + PartialOrd + std::ops::Sub<Output = T> + num_traits::ToPrimitive,
{
    fn min_dist_change_with(&mut self, other: &mut T) -> u32 {
        if self.ub < *other {
            self.lb = self.ub;
            (*other - self.ub).to_u32().unwrap_or(0)
        } else if *other < self.lb {
            self.ub = self.lb;
            (self.lb - *other).to_u32().unwrap_or(0)
        } else {
            self.lb = *other;
            self.ub = *other;
            0
        }
    }
}

/// Point `min_dist_change`: sum of the component changes.
impl<T1, T2, U1, U2> MinDistChange<crate::point::Point<U1, U2>> for crate::point::Point<T1, T2>
where
    T1: MinDistChange<U1>,
    T2: MinDistChange<U2>,
{
    fn min_dist_change_with(&mut self, other: &mut crate::point::Point<U1, U2>) -> u32 {
        self.xcoord.min_dist_change_with(&mut other.xcoord)
            + self.ycoord.min_dist_change_with(&mut other.ycoord)
    }
}

/// Computes the minimum distance, allowing the operands to shrink toward each
/// other.
#[inline]
pub fn min_dist_change<U1: MinDistChange<U2>, U2>(lhs: &mut U1, rhs: &mut U2) -> u32 {
    lhs.min_dist_change_with(rhs)
}

/// Trait for returning the point nearest to a reference value.
pub trait Nearest<T> {
    type Output;

    fn nearest_to(&self, other: &T) -> Self::Output;
}

/// Scalar nearest: the scalar itself.
impl Nearest<i32> for i32 {
    type Output = i32;

    #[inline]
    fn nearest_to(&self, _other: &i32) -> i32 {
        *self
    }
}

/// Interval nearest: clip the reference into the interval.
impl Nearest<i32> for crate::interval::Interval<i32> {
    type Output = i32;

    #[inline]
    fn nearest_to(&self, other: &i32) -> i32 {
        self.nearest_to(*other)
    }
}

/// Point nearest: component-wise clipping.
impl Nearest<crate::point::Point<i32, i32>> for crate::point::Point<i32, i32> {
    type Output = crate::point::Point<i32, i32>;

    #[inline]
    fn nearest_to(&self, _other: &crate::point::Point<i32, i32>) -> Self::Output {
        *self
    }
}

/// Rectangle nearest: clip the reference point into the box.
impl Nearest<crate::point::Point<i32, i32>>
    for crate::point::Point<crate::interval::Interval<i32>, crate::interval::Interval<i32>>
{
    type Output = crate::point::Point<i32, i32>;

    #[inline]
    fn nearest_to(&self, other: &crate::point::Point<i32, i32>) -> Self::Output {
        self.nearest_to(other)
    }
}

/// Returns the object on `lhs` nearest to `rhs`.
#[inline]
pub fn nearest<U1: Nearest<U2>, U2>(lhs: &U1, rhs: &U2) -> U1::Output {
    lhs.nearest_to(rhs)
}

/// Trait for computing the measure (length, area, ...) of an object.
pub trait Measure {
    type Output;

    fn measure(&self) -> Self::Output;
}

impl Measure for i32 {
    type Output = i32;

    #[inline]
    fn measure(&self) -> i32 {
        1
    }
}

impl<T: Copy + std::ops::Sub<Output = T>> Measure for crate::interval::Interval<T> {
    type Output = T;

    #[inline]
    fn measure(&self) -> T {
        self.length()
    }
}

/// Returns the measure of `obj` (1 for scalars).
#[inline]
pub fn measure_of<U: Measure>(obj: &U) -> U::Output {
    obj.measure()
}

/// Trait for computing the center of an object.
pub trait Center {
    type Output;

    fn get_center(&self) -> Self::Output;
}

impl Center for i32 {
    type Output = i32;

    #[inline]
    fn get_center(&self) -> i32 {
        *self
    }
}

impl<T> Center for crate::interval::Interval<T>
where
    T: Copy
        + std::ops::Sub<Output = T>
        + std::ops::Add<Output = T>
        + std::ops::Div<Output = T>
        + num_traits::One,
{
    type Output = T;

    #[inline]
    fn get_center(&self) -> T {
        crate::interval::Interval::get_center(self)
    }
}

/// Returns the center of `obj` (itself for scalars).
#[inline]
pub fn center<U: Center>(obj: &U) -> U::Output {
    obj.get_center()
}

/// Trait for computing the lower corner of an object.
pub trait LowerCorner {
    type Output;

    fn lower_corner(&self) -> Self::Output;
}

impl LowerCorner for i32 {
    type Output = i32;

    #[inline]
    fn lower_corner(&self) -> i32 {
        *self
    }
}

impl<T: Copy> LowerCorner for crate::interval::Interval<T> {
    type Output = T;

    #[inline]
    fn lower_corner(&self) -> T {
        self.lb
    }
}

/// Returns the lower corner of `obj` (itself for scalars).
#[inline]
pub fn lower<U: LowerCorner>(obj: &U) -> U::Output {
    obj.lower_corner()
}

/// Trait for computing the upper corner of an object.
pub trait UpperCorner {
    type Output;

    fn upper_corner(&self) -> Self::Output;
}

impl UpperCorner for i32 {
    type Output = i32;

    #[inline]
    fn upper_corner(&self) -> i32 {
        *self
    }
}

impl<T: Copy> UpperCorner for crate::interval::Interval<T> {
    type Output = T;

    #[inline]
    fn upper_corner(&self) -> T {
        self.ub
    }
}

/// Returns the upper corner of `obj` (itself for scalars).
#[inline]
pub fn upper<U: UpperCorner>(obj: &U) -> U::Output {
    obj.upper_corner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overlap() {
        assert!(1.overlaps(&1));
        assert!(!1.overlaps(&2));
    }

    #[test]
    fn test_contain() {
        assert!(1.contains(&1));
        assert!(!1.contains(&2));
    }

    #[test]
    fn test_min_dist() {
        assert_eq!(1.min_dist_with(&1), 0);
        assert_eq!(1.min_dist_with(&2), 1);
        assert_eq!(2.min_dist_with(&1), 1);
    }

    #[test]
    fn test_displace() {
        assert_eq!(1.displace(&1), 0);
        assert_eq!(1.displace(&2), -1);
        assert_eq!(2.displace(&1), 1);
    }

    #[test]
    fn test_free_overlap_and_contain() {
        use crate::interval::Interval;
        let a = Interval::new(3, 5);
        let b = Interval::new(4, 6);
        assert!(overlap(&a, &b));
        assert!(overlap(&a, &4));
        assert!(!overlap(&a, &9));
        assert!(contain(&a, &4));
        assert!(!contain(&a, &9));
    }

    #[test]
    fn test_free_min_dist() {
        use crate::interval::Interval;
        assert_eq!(min_dist(&1, &3), 2);
        assert_eq!(min_dist(&3, &1), 2);
        assert_eq!(min_dist(&Interval::new(3, 5), &4), 0);
        assert_eq!(min_dist(&Interval::new(3, 5), &6), 1);
        assert_eq!(min_dist(&Interval::new(3, 5), &Interval::new(7, 9)), 2);
    }

    #[test]
    fn test_free_nearest() {
        use crate::interval::Interval;
        assert_eq!(nearest(&1, &3), 1);
        assert_eq!(nearest(&Interval::new(1, 2), &4), 2);
        assert_eq!(nearest(&Interval::new(1, 5), &4), 4);
    }

    #[test]
    fn test_free_measure_center_lower_upper() {
        use crate::interval::Interval;
        assert_eq!(measure_of(&1), 1);
        assert_eq!(measure_of(&Interval::new(1, 2)), 1);
        assert_eq!(center(&1), 1);
        assert_eq!(center(&Interval::new(1, 3)), 2);
        assert_eq!(lower(&Interval::new(1, 3)), 1);
        assert_eq!(upper(&Interval::new(1, 3)), 3);
    }

    #[test]
    fn test_min_dist_change() {
        use crate::interval::Interval;
        let mut a = Interval::new(3, 5);
        let mut b = Interval::new(7, 9);
        assert_eq!(min_dist_change(&mut a, &mut b), 2);
        // Both intervals collapse toward each other.
        assert_eq!(a, Interval::new(5, 5));
        assert_eq!(b, Interval::new(7, 7));

        let mut c = Interval::new(3, 5);
        let mut scalar = 6;
        assert_eq!(min_dist_change(&mut c, &mut scalar), 1);
    }
}
