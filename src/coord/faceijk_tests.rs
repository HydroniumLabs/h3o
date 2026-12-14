use super::*;

/// The walk down the digits, one resolution at a time, that `from_bits`
/// computes in closed form.
fn from_bits_stepwise(
    bits: u64,
    resolution: Resolution,
    base_cell: BaseCell,
) -> FaceIJK {
    let mut fijk = FaceIJK::from(base_cell);
    for res in Resolution::range(Resolution::One, resolution) {
        fijk.coord = if res.is_class3() {
            fijk.coord.down_aperture7::<{ CCW }>()
        } else {
            fijk.coord.down_aperture7::<{ CW }>()
        };
        let direction =
            Direction::new_unchecked(bits::get_direction(bits, res));
        fijk.coord = fijk.coord.neighbor(direction);
    }
    fijk
}

fn check(cell: CellIndex) {
    let bits = u64::from(cell);
    let resolution = cell.resolution();
    let base_cell = cell.base_cell();
    let expected = from_bits_stepwise(bits, resolution, base_cell);
    assert_eq!(
        FaceIJK::from_bits(bits, resolution, base_cell).0,
        expected,
        "{cell}"
    );
    // Pentagons are also decoded with their digits rotated, which can give
    // a deleted subsequence: the sum must not care.
    let rotated = bits::rotate60::<{ CW }>(bits, 1);
    assert_eq!(
        FaceIJK::from_bits(rotated, resolution, base_cell).0,
        from_bits_stepwise(rotated, resolution, base_cell),
        "{cell} rotated"
    );
}

#[test]
fn from_bits_matches_stepwise_coarse() {
    for resolution in Resolution::range(Resolution::Zero, Resolution::Four) {
        for cell in CellIndex::base_cells().flat_map(|b| b.children(resolution))
        {
            check(cell);
        }
    }
}

#[test]
fn from_bits_matches_stepwise_fine() {
    // Random digits below every res 2 cell, at every finer resolution.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut digit = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        u8::try_from(state % 7).expect("digit")
    };
    for cell in
        CellIndex::base_cells().flat_map(|b| b.children(Resolution::Two))
    {
        for resolution in
            Resolution::range(Resolution::Three, Resolution::Fifteen)
        {
            let mut bits = bits::set_resolution(u64::from(cell), resolution);
            for res in Resolution::range(Resolution::Three, resolution) {
                bits = bits::set_direction(bits, digit(), res);
            }
            // Skip deleted pentagon subsequences.
            if let Ok(child) = CellIndex::try_from(bits) {
                check(child);
            }
        }
    }
}

// `DIGIT_IJK` is built at compile time: build it again at run time, and check
// it against the stepwise `down_aperture7`.
#[test]
fn digit_ijk_is_consistent() {
    let table = build_digit_ijk();
    assert!(
        table == DIGIT_IJK,
        "same table at compile time and run time"
    );

    for (n, rows) in table.iter().enumerate() {
        for (r, row) in rows.iter().enumerate() {
            for (d, &ijk) in row.iter().enumerate() {
                let Some(direction) = u8::try_from(d)
                    .ok()
                    .and_then(|d| Direction::try_from(d).ok())
                    .filter(|_| r <= n && (1..7).contains(&d))
                else {
                    assert_eq!(ijk, [0; 3], "n={n} r={r} d={d}");
                    continue;
                };
                let mut coord = CoordIJK::new(0, 0, 0).neighbor(direction);
                for res in r + 1..=n {
                    coord = if res % 2 == 1 {
                        coord.down_aperture7::<{ CCW }>()
                    } else {
                        coord.down_aperture7::<{ CW }>()
                    };
                }
                assert_eq!(
                    CoordIJK::new(ijk[0], ijk[1], ijk[2]),
                    coord,
                    "n={n} r={r} d={d}"
                );
            }
        }
    }
}
