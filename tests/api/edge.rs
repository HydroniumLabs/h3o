use h3o::{CellIndex, Edge, LatLng, Resolution};

#[test]
fn try_from_u8() {
    assert!(Edge::try_from(1).is_ok(), "lower bound");
    assert!(Edge::try_from(3).is_ok(), "valid value");
    assert!(Edge::try_from(6).is_ok(), "upper bound");

    assert!(Edge::try_from(0).is_err(), "out of range, low");
    assert!(Edge::try_from(7).is_err(), "out of range, high");
}

#[test]
fn into_u8() {
    let edge = Edge::try_from(1).expect("edge");
    assert_eq!(u8::from(edge), 1, "lower bound");

    let edge = Edge::try_from(3).expect("edge");
    assert_eq!(u8::from(edge), 3, "valid value");

    let edge = Edge::try_from(6).expect("edge");
    assert_eq!(u8::from(edge), 6, "upper bound");
}

#[test]
fn display() {
    let result = Edge::try_from(3).expect("edge").to_string();
    let expected = "3".to_owned();

    assert_eq!(result, expected);
}

#[test]
fn vertexes() {
    // t_assert(geoAlmostEqual(&startCoord, &boundary.verts[0]),
    //          "start vertex matches first boundary point");
    // t_assert(
    //     geoAlmostEqual(&endCoord, &boundary.verts[boundary.numVerts - 1]),
    //     "end vertex matches last boundary point");

    // San Francisco
    let cell = LatLng::new(37.769377, -122.388903)
        .unwrap()
        .to_cell(Resolution::Nine);
    let ring = cell.grid_ring_fast(1).collect::<Option<Vec<_>>>().unwrap();
    let edge = cell.edge(ring[0]).unwrap();

    let (start, end) = edge.vertexes();
    assert_ne!(start, end, "start and end vertexes differ");

    // Both vertexes should belong to the origin cell.
    let cell_verts = cell.vertexes().collect::<Vec<_>>();
    assert!(cell_verts.contains(&start), "start belongs to the origin");
    assert!(cell_verts.contains(&end), "end belongs to the origin");

    // The vertexes should match the ends of the edge boundary.
    let boundary = edge.boundary();
    let start = LatLng::from(start);
    let end = LatLng::from(end);
    assert_eq!(start, boundary[0], "start matches first boundary point");
    assert_eq!(end, boundary[1], "end matches last boundary point");
}

#[test]
fn edge_to_vertexes_pentagon() {
    let pentagon = CellIndex::try_from(0x823007fffffffff).unwrap();

    for edge in pentagon.edges() {
        let (start, end) = edge.vertexes();

        assert_ne!(start, end, "pentagon start and end vertexes differ");
    }
}
