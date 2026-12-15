use float_eq::assert_float_eq;
use h3o::CellIndex;

// Transmeridian cell paired with an adjacent cell that is not.
// Their areas must be similar.
#[test]
fn cell_area_antimeridian() {
    let pairs = [
        (0x8d056898db628bf, 0x8d056898db62d7f),
        (0x8e32b605c51e067, 0x8e32b605c51e15f),
        (0x8f7f809893b5b9d, 0x8f7f809893b5b9c),
    ];
    for (c1, c2) in pairs {
        let a1 = CellIndex::try_from(c1).unwrap().area_rads2();
        let a2 = CellIndex::try_from(c2).unwrap().area_rads2();

        assert_float_eq!(a1, a2, abs <= 1e-5);
    }
}
