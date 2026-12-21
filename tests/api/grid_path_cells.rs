use h3o::{CellIndex, Resolution};

// Some path that fails from src->dst can be computed by dst->src instead.
#[test]
fn pentagon_reverse_interpolation() {
    let start = CellIndex::try_from(0x820807fffffffff).unwrap();
    let end = CellIndex::try_from(0x8208e7fffffffff).unwrap();

    let path = start.grid_path_cells::<Vec<_>>(end).ok().unwrap();

    assert_path_is_valid(start, end, &path, "reverse interpolation");
}

// There are still cases where `gridDistance` succeeds but interpolation fails.
#[test]
fn known_failure() {
    let start = CellIndex::try_from(0x8411b61ffffffff).unwrap();
    let end = CellIndex::try_from(0x84016d3ffffffff).unwrap();

    assert!(start.grid_path_cells::<Vec<_>>(end).is_err());
}

macro_rules! exhaustive_test {
    ($name:ident, $resolution:literal) => {
        #[test]
        fn $name() {
            let resolution =
                Resolution::try_from($resolution).expect("index resolution");
            for index in CellIndex::base_cells()
                .flat_map(|index| index.children(resolution))
            {
                let result = index.grid_path_cells::<Vec<_>>(index);
                if let Ok(path) = result {
                    assert_path_is_valid(
                        index,
                        index,
                        &path,
                        "path to self for {index}",
                    );
                }

                for neighbor in index.grid_disk::<Vec<_>>(5) {
                    let result = index.grid_path_cells::<Vec<_>>(neighbor);

                    if let Ok(path) = result {
                        assert_path_is_valid(
                            index,
                            neighbor,
                            &path,
                            "path from {index} to {neighbor}",
                        );
                    }
                }
            }
        }
    };
}

exhaustive_test!(exhaustive_res0, 0);
exhaustive_test!(exhaustive_res1, 1);
exhaustive_test!(exhaustive_res2, 2);

// -----------------------------------------------------------------------------

fn assert_path_is_valid(
    start: CellIndex,
    end: CellIndex,
    path: &[CellIndex],
    msg: &str,
) {
    assert_eq!(
        path.first(),
        Some(&start),
        "{msg}: path starts with start index"
    );
    assert_eq!(path.last(), Some(&end), "{msg}: path ends with end index");

    for pair in path.windows(2) {
        assert!(
            pair[0].is_neighbor_with(pair[1]).unwrap(),
            "{msg}: path is contiguous"
        );
    }
}
