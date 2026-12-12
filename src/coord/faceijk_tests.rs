use super::*;

#[test]
fn exhaustive_res0_4() {
    for cell in Resolution::range(Resolution::Zero, Resolution::Four).flat_map(
        |resolution| {
            CellIndex::base_cells()
                .flat_map(move |base| base.children(resolution))
        },
    ) {
        check(cell);
    }
}

#[test]
fn random_res15() {
    const RESOLUTION: Resolution = Resolution::Fifteen;

    for base_cell in CellIndex::base_cells() {
        for _ in 0..1000 {
            let max = base_cell.children_count(RESOLUTION);
            let position = rand::random_range(0..max);
            let index = base_cell.child_at(position, RESOLUTION).unwrap();
            check(index);
        }
    }
}

// -----------------------------------------------------------------------------

fn check(cell: CellIndex) {
    let bits = u64::from(cell);
    let resolution = cell.resolution();
    let base_cell = cell.base_cell();

    let expected = iterative_from_bits(bits, resolution, base_cell);
    let result = FaceIJK::from_bits(bits, resolution, base_cell).0;
    assert_eq!(result, expected, "{cell}");

    // Also check that both version agree even with a rotation!
    // Some codepath dealing with pentagon might rotate the cell (e.g. in
    // `neighbor_rotations`) so make sure we didn't break anything there.
    let rotated = bits::rotate60::<{ CW }>(bits, 1);
    let expected = iterative_from_bits(rotated, resolution, base_cell);
    let result = FaceIJK::from_bits(rotated, resolution, base_cell).0;
    assert_eq!(result, expected, "{cell} rotated");
}

// Old iterative approach.
fn iterative_from_bits(
    bits: u64,
    resolution: Resolution,
    base_cell: BaseCell,
) -> FaceIJK {
    let mut fijk = FaceIJK::from(base_cell);
    for res in Resolution::range(Resolution::One, resolution) {
        if res.is_class3() {
            fijk.coord = fijk.coord.down_aperture7::<{ CCW }>();
        } else {
            fijk.coord = fijk.coord.down_aperture7::<{ CW }>();
        }
        let direction =
            Direction::new_unchecked(bits::get_direction(bits, res));
        fijk.coord = fijk.coord.neighbor(direction);
    }
    fijk
}
