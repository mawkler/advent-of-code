use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

/// A 2D coordinate, also usable as a vector (offset between two coordinates).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coordinate<T = i64>(pub T, pub T);

impl<T: Copy + Add<Output = T> + Div<Output = T> + From<u8>> Coordinate<T> {
    /// The point halfway between `self` and `other`, rounded like `T`'s division.
    pub fn midpoint(self, other: Self) -> Self {
        (self + other) / T::from(2)
    }
}

impl<T> From<(T, T)> for Coordinate<T> {
    fn from((x, y): (T, T)) -> Self {
        Self(x, y)
    }
}

impl<T> From<Coordinate<T>> for (T, T) {
    fn from(Coordinate(x, y): Coordinate<T>) -> Self {
        (x, y)
    }
}

impl<T: fmt::Display> fmt::Display for Coordinate<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

impl<T: Add<Output = T>> Add for Coordinate<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl<T: Sub<Output = T>> Sub for Coordinate<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl<T: Neg<Output = T>> Neg for Coordinate<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
}

/// Scalar multiplication.
impl<T: Copy + Mul<Output = T>> Mul<T> for Coordinate<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self {
        Self(self.0 * rhs, self.1 * rhs)
    }
}

/// Scalar division.
impl<T: Copy + Div<Output = T>> Div<T> for Coordinate<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self {
        Self(self.0 / rhs, self.1 / rhs)
    }
}

impl<T: AddAssign> AddAssign for Coordinate<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}

impl<T: SubAssign> SubAssign for Coordinate<T> {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
        self.1 -= rhs.1;
    }
}

impl<T: Copy + MulAssign> MulAssign<T> for Coordinate<T> {
    fn mul_assign(&mut self, rhs: T) {
        self.0 *= rhs;
        self.1 *= rhs;
    }
}

impl<T: Copy + DivAssign> DivAssign<T> for Coordinate<T> {
    fn div_assign(&mut self, rhs: T) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let a = Coordinate(3, 4);
        let b = Coordinate(1, -2);

        assert_eq!(a + b, Coordinate(4, 2));
        assert_eq!(a - b, Coordinate(2, 6));
        assert_eq!(-a, Coordinate(-3, -4));
        assert_eq!(a * 2, Coordinate(6, 8));
        assert_eq!(a / 2, Coordinate(1, 2));
    }

    #[test]
    fn assign_ops() {
        let mut c = Coordinate(3, 4);
        c += Coordinate(1, 1);
        c -= Coordinate(2, 0);
        c *= 3;
        c /= 2;

        assert_eq!(c, Coordinate(3, 7));
    }

    #[test]
    fn midpoint() {
        let a = Coordinate(0, 0);
        let b = Coordinate(10, -4);

        assert_eq!(a.midpoint(b), Coordinate(5, -2));
    }

    #[test]
    fn conversions() {
        let c: Coordinate<i32> = (1, 2).into();
        let t: (i32, i32) = c.into();

        assert_eq!(c, Coordinate(1, 2));
        assert_eq!(t, (1, 2));
        assert_eq!(c.to_string(), "1,2");
    }
}
