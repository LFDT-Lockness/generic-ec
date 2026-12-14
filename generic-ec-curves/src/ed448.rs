//! Ed448 curve
//!
//! Based on [`ed448_goldilocks`] crate.
//!
//! Note that the backend crate does not have a stable release yet, so we do not expose its types
//! in the public API: [`Point`] and [`Scalar`] are opaque wrappers. This allows us to update
//! or replace the backend without a breaking change.

use generic_ec_core::coords::Sign;

use ed448_goldilocks::{CompressedEdwardsY, EdwardsPoint, EdwardsScalar};
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, CtOption};

/// Ed448 curve
///
/// Note that the curve has cofactor 4. Points may have torsion component. The torsion
/// check is performed separately via [`SmallFactor`](generic_ec_core::SmallFactor).
///
/// ## Affine coordinates
/// Curve exposes affine coordinates of points: [`AlwaysHasAffineY`], [`AlwaysHasAffineYAndSign`],
/// [`HasAffineX`], [`HasAffineY`], [`HasAffineXY`] are implemented. Coordinates are big-endian
/// integers below `p`. Sign of `x` coordinate is defined as in RFC 8032: `x` is negative iff
/// it's odd.
///
/// Note that, as the curve is in complete form, every point (including identity `(0, 1)`) has
/// coordinates, so `HasAffineX`, `HasAffineY`, `HasAffineXY` never return `None`.
///
/// [`AlwaysHasAffineY`]: generic_ec_core::coords::AlwaysHasAffineY
/// [`AlwaysHasAffineYAndSign`]: generic_ec_core::coords::AlwaysHasAffineYAndSign
/// [`HasAffineX`]: generic_ec_core::coords::HasAffineX
/// [`HasAffineY`]: generic_ec_core::coords::HasAffineY
/// [`HasAffineXY`]: generic_ec_core::coords::HasAffineXY
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, Default, zeroize::Zeroize)]
pub struct Ed448 {
    _private: (),
}

impl generic_ec_core::Curve for Ed448 {
    const CURVE_NAME: &'static str = "ed448";

    type Point = Point;
    type Scalar = Scalar;

    type CompressedPointArray = <Point as generic_ec_core::CompressedEncoding>::Bytes;
    type UncompressedPointArray = <Point as generic_ec_core::UncompressedEncoding>::Bytes;

    type ScalarArray = <Scalar as generic_ec_core::IntegerEncoding>::Bytes;

    type CoordinateArray = [u8; 56];
}

/// Ed448 point
///
/// Wraps a point from [`ed448_goldilocks`] crate. The wrapped value is intentionally not exposed
/// as the backend crate does not have a stable release yet.
#[derive(Clone, Copy, PartialEq, Eq, zeroize::Zeroize)]
pub struct Point(EdwardsPoint);

impl generic_ec_core::Additive for Point {
    #[inline]
    fn add(a: &Self, b: &Self) -> Self {
        Self(a.0 + b.0)
    }

    #[inline]
    fn sub(a: &Self, b: &Self) -> Self {
        Self(a.0 - b.0)
    }

    #[inline]
    fn negate(x: &Self) -> Self {
        Self(-x.0)
    }

    #[inline]
    fn double(x: &Self) -> Self {
        Self(x.0.double())
    }
}

impl From<generic_ec_core::CurveGenerator> for Point {
    #[inline]
    fn from(_: generic_ec_core::CurveGenerator) -> Self {
        Self(EdwardsPoint::GENERATOR)
    }
}

impl generic_ec_core::Zero for Point {
    #[inline]
    fn zero() -> Self {
        Self(EdwardsPoint::IDENTITY)
    }

    #[inline]
    fn is_zero(x: &Self) -> Choice {
        x.0.ct_eq(&EdwardsPoint::IDENTITY)
    }
}

impl generic_ec_core::OnCurve for Point {
    #[inline]
    fn is_on_curve(&self) -> Choice {
        self.0.is_on_curve()
    }
}

impl generic_ec_core::SmallFactor for Point {
    #[inline]
    fn is_torsion_free(&self) -> Choice {
        self.0.is_torsion_free()
    }
}

impl ConstantTimeEq for Point {
    #[inline]
    fn ct_eq(&self, other: &Self) -> Choice {
        self.0.ct_eq(&other.0)
    }
}

impl ConditionallySelectable for Point {
    #[inline]
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self(EdwardsPoint::conditional_select(&a.0, &b.0, choice))
    }
}

impl generic_ec_core::CompressedEncoding for Point {
    /// Point is encoded as described in RFC 8032: 56 bytes of little-endian `y` coordinate
    /// followed by a byte with the sign of `x` coordinate in the most significant bit
    type Bytes = [u8; 57];

    fn to_bytes_compressed(&self) -> Self::Bytes {
        self.0.to_affine().compress().to_bytes()
    }
}

impl generic_ec_core::UncompressedEncoding for Point {
    type Bytes = <Self as generic_ec_core::CompressedEncoding>::Bytes;

    fn to_bytes_uncompressed(&self) -> Self::Bytes {
        <Self as generic_ec_core::CompressedEncoding>::to_bytes_compressed(self)
    }
}

impl generic_ec_core::Decode for Point {
    fn decode(bytes: &[u8]) -> Option<Self> {
        let bytes: [u8; 57] = bytes.try_into().ok()?;
        // We do not use `CompressedEdwardsY::decompress` as it additionally checks that
        // point is torsion-free, which is costly and which is done separately by `generic-ec`
        // via `SmallFactor` trait. Point returned by `decompress_unchecked` is guaranteed to
        // be on curve.
        let point: Option<ed448_goldilocks::AffinePoint> =
            CompressedEdwardsY(bytes).decompress_unchecked().into();
        let point = point?;

        // `decompress_unchecked` accepts non-canonical encodings: it ignores bits 448..454,
        // it does not check that `y < p`, and it accepts `x = 0` with the sign bit set.
        // RFC 8032 requires all of these to be rejected. We enforce that by re-encoding
        // the decoded point (which is cheap as the point is already affine) and requiring
        // the encoding to match the input bit-for-bit.
        let is_canonical: bool = point.compress().as_bytes().ct_eq(&bytes).into();
        if !is_canonical {
            return None;
        }

        Some(Self(point.to_edwards()))
    }
}

impl core::cmp::PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl core::cmp::Ord for Point {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0
            .to_affine()
            .compress()
            .as_bytes()
            .cmp(other.0.to_affine().compress().as_bytes())
    }
}

impl core::hash::Hash for Point {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.to_affine().compress().as_bytes().hash(state)
    }
}

impl Default for Point {
    fn default() -> Self {
        Self(EdwardsPoint::IDENTITY)
    }
}

// ---------------------------------------------------------------------------
// Affine coordinates
// ---------------------------------------------------------------------------

/// Converts a field element from little-endian (as used by the backend library and RFC 8032)
/// to big-endian (as used by `generic-ec` coordinates)
#[inline]
fn le_to_be(mut bytes: [u8; 56]) -> [u8; 56] {
    bytes.reverse();
    bytes
}

/// Sign of `x` coordinate as defined in RFC 8032: `x` is negative iff it's odd
#[inline]
fn x_sign(x_le: &[u8; 56]) -> Sign {
    if x_le[0] & 1 == 1 {
        Sign::Negative
    } else {
        Sign::NonNegative
    }
}

impl generic_ec_core::coords::AlwaysHasAffineY for Ed448 {
    fn y(point: &Point) -> [u8; 56] {
        le_to_be(point.0.to_affine().y())
    }
}

impl generic_ec_core::coords::AlwaysHasAffineYAndSign for Ed448 {
    fn y_and_sign(point: &Point) -> (Sign, [u8; 56]) {
        let affine = point.0.to_affine();
        (x_sign(&affine.x()), le_to_be(affine.y()))
    }

    fn from_y_and_sign(x_sign: Sign, y: &[u8; 56]) -> Option<Point> {
        // `y` and sign of `x` is exactly what RFC 8032 point encoding consists of, so we
        // assemble the encoding and reuse `Decode` impl which also enforces that `y` is
        // canonical and that `x = 0` doesn't come with negative sign
        let mut bytes = [0u8; 57];
        bytes[..56].copy_from_slice(&le_to_be(*y));
        bytes[56] = match x_sign {
            Sign::Negative => 0x80,
            Sign::NonNegative => 0x00,
        };
        <Point as generic_ec_core::Decode>::decode(&bytes)
    }
}

impl generic_ec_core::coords::HasAffineX for Ed448 {
    fn x(point: &Point) -> Option<[u8; 56]> {
        Some(le_to_be(point.0.to_affine().x()))
    }
}

impl generic_ec_core::coords::HasAffineY for Ed448 {
    fn y(point: &Point) -> Option<[u8; 56]> {
        Some(<Self as generic_ec_core::coords::AlwaysHasAffineY>::y(
            point,
        ))
    }
}

impl generic_ec_core::coords::HasAffineXY for Ed448 {
    fn x_and_y(point: &Point) -> Option<([u8; 56], [u8; 56])> {
        let affine = point.0.to_affine();
        Some((le_to_be(affine.x()), le_to_be(affine.y())))
    }

    fn from_x_and_y(x: &[u8; 56], y: &[u8; 56]) -> Option<Point> {
        // Backend library doesn't validate that coordinates are canonical (i.e. below `p`),
        // so we reconstruct the point from `y` and sign of `x` (which does the validation),
        // and then check that `x` matches
        let x_le = le_to_be(*x);
        let point = <Self as generic_ec_core::coords::AlwaysHasAffineYAndSign>::from_y_and_sign(
            x_sign(&x_le),
            y,
        )?;
        let x_matches: bool = point.0.to_affine().x().ct_eq(&x_le).into();
        x_matches.then_some(point)
    }
}

/// Ed448 scalar
///
/// Wraps a scalar from [`ed448_goldilocks`] crate. The wrapped value is intentionally not exposed
/// as the backend crate does not have a stable release yet.
#[derive(Default, Clone, Copy, PartialEq, Eq, zeroize::Zeroize)]
pub struct Scalar(EdwardsScalar);

impl Scalar {
    /// Scalar equal to 1
    pub const ONE: Self = Self(EdwardsScalar::ONE);
    /// Scalar equal to 0
    pub const ZERO: Self = Self(EdwardsScalar::ZERO);
}

impl generic_ec_core::Additive for Scalar {
    #[inline]
    fn add(a: &Self, b: &Self) -> Self {
        Self(a.0 + b.0)
    }

    #[inline]
    fn sub(a: &Self, b: &Self) -> Self {
        Self(a.0 - b.0)
    }

    #[inline]
    fn negate(x: &Self) -> Self {
        Self(-x.0)
    }
}

impl generic_ec_core::Multiplicative<Scalar> for Scalar {
    type Output = Scalar;

    #[inline]
    fn mul(a: &Self, b: &Scalar) -> Self::Output {
        Self(a.0 * b.0)
    }
}

impl generic_ec_core::Multiplicative<Point> for Scalar {
    type Output = Point;

    #[inline]
    fn mul(a: &Self, b: &Point) -> Self::Output {
        Point(b.0 * a.0)
    }
}

impl generic_ec_core::Multiplicative<generic_ec_core::CurveGenerator> for Scalar {
    type Output = Point;

    #[inline]
    fn mul(a: &Self, _: &generic_ec_core::CurveGenerator) -> Self::Output {
        Point(EdwardsPoint::GENERATOR * a.0)
    }
}

impl generic_ec_core::Invertible for Scalar {
    fn invert(x: &Self) -> CtOption<Self> {
        CtOption::new(Self(x.0.invert()), !generic_ec_core::Zero::is_zero(x))
    }
}

impl generic_ec_core::Zero for Scalar {
    fn zero() -> Self {
        Self::ZERO
    }

    fn is_zero(x: &Self) -> Choice {
        x.0.ct_eq(&EdwardsScalar::ZERO)
    }
}

impl generic_ec_core::One for Scalar {
    fn one() -> Self {
        Self::ONE
    }

    fn is_one(x: &Self) -> Choice {
        x.0.ct_eq(&EdwardsScalar::ONE)
    }
}

impl generic_ec_core::FromUniformBytes for Scalar {
    /// 84 bytes
    ///
    /// `L = ceil((ceil(log2(q)) + k) / 8) = ceil((446 + 224) / 8) = 84` bytes are enough to
    /// guarantee the uniform distribution
    type Bytes = [u8; 84];

    fn from_uniform_bytes(bytes: &Self::Bytes) -> Self {
        let mut bytes_be = [0u8; 112];
        bytes_be[112 - 84..].copy_from_slice(bytes);
        <Self as generic_ec_core::Reduce<112>>::from_be_array_mod_order(&bytes_be)
    }
}

impl generic_ec_core::SamplableVartime for Scalar {
    fn random_vartime(rng: &mut impl rand_core::RngCore) -> Self {
        let mut bytes = [0u8; 56];
        loop {
            rng.fill_bytes(&mut bytes);
            // Clear 2 most significant bits, so that sampled integer is below `2^446 < 2q`,
            // i.e. rejection probability is negligible
            bytes[55] &= 0x3f;
            if let Some(scalar) =
                <Self as generic_ec_core::IntegerEncoding>::from_le_bytes_exact(&bytes)
            {
                break scalar;
            }
        }
    }
}

impl ConstantTimeEq for Scalar {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.0.ct_eq(&other.0)
    }
}

impl ConditionallySelectable for Scalar {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self(EdwardsScalar::conditional_select(&a.0, &b.0, choice))
    }
}

impl generic_ec_core::IntegerEncoding for Scalar {
    type Bytes = [u8; 56];

    fn to_be_bytes(&self) -> Self::Bytes {
        let mut bytes = self.to_le_bytes();
        bytes.reverse();
        bytes
    }

    fn to_le_bytes(&self) -> Self::Bytes {
        self.0.to_bytes()
    }

    fn from_be_bytes_exact(bytes: &Self::Bytes) -> Option<Self> {
        let mut bytes = *bytes;
        bytes.reverse();
        Self::from_le_bytes_exact(&bytes)
    }

    fn from_le_bytes_exact(bytes: &Self::Bytes) -> Option<Self> {
        let mut bytes57 = ed448_goldilocks::EdwardsScalarBytes::default();
        bytes57[..56].copy_from_slice(bytes);
        Option::from(EdwardsScalar::from_canonical_bytes(&bytes57)).map(Self)
    }

    fn from_be_bytes_mod_order(bytes: &[u8]) -> Self {
        crate::utils::scalar_from_be_bytes_mod_order_reducing::<_, 56>(bytes, &Self::ONE)
    }

    fn from_le_bytes_mod_order(bytes: &[u8]) -> Self {
        crate::utils::scalar_from_le_bytes_mod_order_reducing::<_, 56>(bytes, &Self::ONE)
    }
}

impl core::cmp::PartialOrd for Scalar {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl core::cmp::Ord for Scalar {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl core::hash::Hash for Scalar {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bytes().hash(state)
    }
}

impl generic_ec_core::Reduce<56> for Scalar {
    fn from_be_array_mod_order(bytes: &[u8; 56]) -> Self {
        let mut bytes = *bytes;
        bytes.reverse();
        Self::from_le_array_mod_order(&bytes)
    }
    fn from_le_array_mod_order(bytes: &[u8; 56]) -> Self {
        let mut bytes57 = ed448_goldilocks::EdwardsScalarBytes::default();
        bytes57[..56].copy_from_slice(bytes);
        Self(EdwardsScalar::from_bytes_mod_order(&bytes57))
    }
}

impl generic_ec_core::Reduce<112> for Scalar {
    fn from_be_array_mod_order(bytes: &[u8; 112]) -> Self {
        let mut bytes = *bytes;
        bytes.reverse();
        Self::from_le_array_mod_order(&bytes)
    }
    fn from_le_array_mod_order(bytes: &[u8; 112]) -> Self {
        let mut bytes114 = ed448_goldilocks::WideEdwardsScalarBytes::default();
        bytes114[..112].copy_from_slice(bytes);
        Self(EdwardsScalar::from_bytes_mod_order_wide(&bytes114))
    }
}

#[cfg(test)]
mod tests {
    use generic_ec_core::{CompressedEncoding, Decode, Zero};

    use super::Point;

    /// Goldilocks prime `p = 2^448 - 2^224 - 1` in little-endian
    const P_LE: [u8; 56] = {
        let mut p = [0xffu8; 56];
        p[28] = 0xfe;
        p
    };

    fn generator() -> Point {
        Point(ed448_goldilocks::EdwardsPoint::GENERATOR)
    }

    /// Adds two little-endian integers, panics on overflow
    fn add_le(a: &[u8; 56], b: &[u8; 56]) -> [u8; 56] {
        let mut out = [0u8; 56];
        let mut carry = 0u16;
        for i in 0..56 {
            let s = u16::from(a[i]) + u16::from(b[i]) + carry;
            out[i] = s as u8;
            carry = s >> 8;
        }
        assert_eq!(carry, 0, "overflow");
        out
    }

    #[test]
    fn canonical_encodings_decode() {
        for point in [generator(), Point::zero()] {
            let bytes = point.to_bytes_compressed();
            assert!(Point::decode(&bytes) == Some(point));
        }
    }

    #[test]
    fn rejects_unused_high_bits() {
        // Bits 448..454 of the encoding are not used and must be zero
        let bytes = generator().to_bytes_compressed();
        for bit in 0..7 {
            let mut bytes = bytes;
            bytes[56] |= 1 << bit;
            assert!(Point::decode(&bytes).is_none(), "bit {bit}");
        }
    }

    #[test]
    fn rejects_sign_bit_when_x_is_zero() {
        // Identity point is `(0, 1)`. Its encoding with sign bit set must be rejected
        let mut bytes = Point::zero().to_bytes_compressed();
        assert_eq!(bytes[56], 0);
        bytes[56] = 0x80;
        assert!(Point::decode(&bytes).is_none());
    }

    #[test]
    fn rejects_non_reduced_y() {
        // Identity point has `y = 1`. `y = 1 + p` is below 2^448 and is non-canonical
        // encoding of the same point
        let mut one = [0u8; 56];
        one[0] = 1;
        let mut bytes = [0u8; 57];
        bytes[..56].copy_from_slice(&add_le(&one, &P_LE));
        assert!(Point::decode(&bytes).is_none());
    }

    #[test]
    fn rejects_wrong_length() {
        let bytes = generator().to_bytes_compressed();
        assert!(Point::decode(&bytes[..56]).is_none());
        let mut longer = bytes.to_vec();
        longer.push(0);
        assert!(Point::decode(&longer).is_none());
    }

    mod coords {
        use generic_ec_core::coords::{
            AlwaysHasAffineY, AlwaysHasAffineYAndSign, HasAffineX, HasAffineXY, HasAffineY, Sign,
        };
        use generic_ec_core::{Additive, CompressedEncoding, Zero};

        use super::{generator, P_LE};
        use crate::ed448::{Ed448, Point};

        fn one_be() -> [u8; 56] {
            let mut one = [0u8; 56];
            one[55] = 1;
            one
        }

        #[test]
        fn coords_are_consistent_with_encoding() {
            for point in [generator(), Point::zero(), Point::negate(&generator())] {
                let encoding = point.to_bytes_compressed();

                let (sign, y) = Ed448::y_and_sign(&point);
                let mut y_le = y;
                y_le.reverse();
                assert_eq!(y_le, encoding[..56]);
                assert_eq!(sign == Sign::Negative, encoding[56] & 0x80 != 0);

                assert_eq!(<Ed448 as AlwaysHasAffineY>::y(&point), y);
                assert_eq!(<Ed448 as HasAffineY>::y(&point), Some(y));
                let (x, y2) = Ed448::x_and_y(&point).unwrap();
                assert_eq!(y2, y);
                assert_eq!(<Ed448 as HasAffineX>::x(&point), Some(x));
                // Sign of `x` is its parity
                assert_eq!(sign == Sign::Negative, x[55] & 1 == 1);

                assert!(Ed448::from_y_and_sign(sign, &y) == Some(point));
                assert!(Ed448::from_x_and_y(&x, &y) == Some(point));
            }
        }

        #[test]
        fn identity_has_coords() {
            let identity = Point::zero();
            assert_eq!(Ed448::x_and_y(&identity), Some(([0u8; 56], one_be())));
            assert_eq!(Ed448::y_and_sign(&identity), (Sign::NonNegative, one_be()));
        }

        #[test]
        fn rejects_invalid_coords() {
            let (gen_x, gen_y) = Ed448::x_and_y(&generator()).unwrap();

            // `x = 0` with negative sign
            assert!(Ed448::from_y_and_sign(Sign::Negative, &one_be()).is_none());
            // `x` and `y` are both valid coordinates, but of different points
            assert!(Ed448::from_x_and_y(&gen_x, &one_be()).is_none());
            assert!(Ed448::from_x_and_y(&[0u8; 56], &gen_y).is_none());
            // `x = p` is non-canonical encoding of `x = 0`
            let mut p_be = P_LE;
            p_be.reverse();
            assert!(Ed448::from_x_and_y(&p_be, &one_be()).is_none());
            // `y = p` is non-canonical encoding of `y = 0`, (x, 0) with x = 1 is a valid point
            // (of order 2) but non-canonical `y` must be rejected
            assert!(Ed448::from_y_and_sign(Sign::NonNegative, &p_be).is_none());
            assert!(Ed448::from_x_and_y(&one_be(), &p_be).is_none());
        }
    }
}
