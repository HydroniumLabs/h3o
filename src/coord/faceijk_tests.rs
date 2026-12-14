use super::*;
use crate::LatLng;

/// The directions one resolution at a time, as before `STEPS`: the oracle.
fn directions_bits_from_ijk_stepwise(
    mut ijk: CoordIJK,
    bits: &mut u64,
    resolution: Resolution,
) -> CoordIJK {
    for res in Resolution::range(Resolution::One, resolution).rev() {
        let last_ijk = ijk;
        let last_center = if res.is_class3() {
            ijk = ijk.up_aperture7::<{ CCW }>();
            ijk.down_aperture7::<{ CCW }>()
        } else {
            ijk = ijk.up_aperture7::<{ CW }>();
            ijk.down_aperture7::<{ CW }>()
        };

        let diff = (last_ijk - last_center).normalize();
        let direction = Direction::try_from(diff).expect("unit IJK coordinate");
        *bits = bits::set_direction(*bits, direction.into(), res);
    }

    ijk
}

fn assert_same(ijk: CoordIJK, resolution: Resolution) {
    let initial = bits::set_resolution(DEFAULT_CELL_INDEX, resolution);
    let mut expected_bits = initial;
    let expected =
        directions_bits_from_ijk_stepwise(ijk, &mut expected_bits, resolution);
    let mut bits = initial;
    let result = directions_bits_from_ijk(ijk, &mut bits, resolution);

    assert_eq!(
        bits, expected_bits,
        "directions of {ijk:?} at {resolution:?}"
    );
    assert_eq!(result, expected, "base IJK of {ijk:?} at {resolution:?}");
}

/// A small deterministic generator (`SplitMix64`), to avoid a dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// In [0; 1): 52 random bits as the mantissa of a number in [1; 2).
    fn unit(&mut self) -> f64 {
        f64::from_bits((0x3ff << 52) | (self.next() >> 12)) - 1.
    }
}

// Every class of `(i mod 49, j mod 49)`, around the origin and far from it,
// at every resolution.
#[test]
fn directions_match_stepwise_on_every_class() {
    for resolution in Resolution::range(Resolution::One, Resolution::Fifteen) {
        for base in [(0, 0), (-49 * 17, 49 * 5), (49 * 1000, 49 * 2000)] {
            for x in 0..49 {
                for y in 0..49 {
                    let ijk =
                        CoordIJK::new(base.0 + x, base.1 + y, 0).normalize();
                    assert_same(ijk, resolution);
                }
            }
        }
    }
}

// Coordinates of real points, from `LatLng::to_cell`'s own projection.
#[test]
fn directions_match_stepwise_on_points() {
    let mut rng = Rng(0x5eed);
    for resolution in Resolution::range(Resolution::Zero, Resolution::Fifteen) {
        for _ in 0..20_000 {
            let lat = 2.0_f64.mul_add(rng.unit(), -1.).asin().to_degrees();
            let lng = 360.0_f64.mul_add(rng.unit(), -180.);
            let ll = LatLng::new(lat, lng).expect("valid coordinates");
            let fijk = FaceIJK::from_vec3d(ll.into(), resolution);
            assert_same(fijk.coord, resolution);
        }
    }
}

#[test]
fn round_seventh_matches_float_rounding() {
    for n in -100_000..=100_000 {
        #[expect(clippy::cast_possible_truncation, reason = "small values")]
        let expected = (f64::from(n) / 7.).round() as i32;
        assert_eq!(round_seventh(n), expected, "round({n} / 7)");
    }
}

// `STEPS` and `PAIRS` are built at compile time: build them again at run
// time, and check that each entry's offset brings its class back to a multiple
// of the modulus.
#[test]
fn steps_are_consistent() {
    let steps = build_steps(4, 49);
    assert_eq!(steps, STEPS, "same table at compile time and run time");
    check_table(&steps, 49, 0x1000);

    let pairs = build_steps(2, 7);
    assert_eq!(pairs, PAIRS, "same table at compile time and run time");
    check_table(&pairs, 7, 0x40);
}

fn check_table<const LEN: usize>(
    steps: &[[Step; LEN]; 2],
    modulus: i32,
    bound: u16,
) {
    for table in steps {
        for (index, step) in table.iter().enumerate() {
            let index = i32::try_from(index).expect("small index");
            let (i, j) = (index / modulus, index % modulus);
            let (oi, oj) = (i32::from(step.offset_i), i32::from(step.offset_j));
            assert_eq!((i - oi) % modulus, 0, "class {index}");
            assert_eq!((j - oj) % modulus, 0, "class {index}");
            assert!(step.directions < bound, "direction bits in {index}");
        }
    }
}
