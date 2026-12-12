//! Various precomputed data about each of the 20 icosahedron face.

use crate::{
    NUM_ICOSA_FACES,
    coord::{CoordIJK, Vec3d},
    error,
};
use core::fmt;

// -----------------------------------------------------------------------------

/// An icosahedron face.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Default)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Face(u8);

impl Face {
    /// Initializes a new `Face` using a value that may be out of range.
    ///
    /// # Safety
    ///
    /// The value must be a valid face.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "cannot because assert"
    )]
    pub(crate) const fn new_unchecked(value: usize) -> Self {
        debug_assert!(value < NUM_ICOSA_FACES, "face out of range");
        Self(value as u8)
    }
}

impl From<Face> for usize {
    fn from(value: Face) -> Self {
        Self::from(value.0)
    }
}

impl From<Face> for u8 {
    fn from(value: Face) -> Self {
        value.0
    }
}

impl TryFrom<u8> for Face {
    type Error = error::InvalidFace;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if usize::from(value) >= NUM_ICOSA_FACES {
            return Err(Self::Error::new(value, "out of range"));
        }

        Ok(Self(value))
    }
}

impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// -----------------------------------------------------------------------------

/// A set of icosahedron faces.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct FaceSet(u32);

impl FaceSet {
    /// Initializes a new empty set of faces.
    pub(crate) const fn new() -> Self {
        Self(0)
    }

    /// Adds a new face into the set.
    pub(crate) fn insert(&mut self, face: Face) {
        let offset = u8::from(face);
        self.0 |= 1 << u32::from(offset);
    }

    /// Returns the number of faces in the set.
    ///
    /// # Example
    ///
    /// ```
    /// let index = h3o::CellIndex::try_from(0x089283470803ffff)?;
    /// let faces = index.icosahedron_faces();
    /// assert_eq!(faces.len(), 1);
    /// # Ok::<(), h3o::error::InvalidCellIndex>(())
    /// ```
    #[must_use]
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Returns whether the set is empty or not.
    ///
    /// # Example
    ///
    /// ```
    /// let index = h3o::CellIndex::try_from(0x089283470803ffff)?;
    /// let faces = index.icosahedron_faces();
    /// assert!(!faces.is_empty());
    /// # Ok::<(), h3o::error::InvalidCellIndex>(())
    /// ```
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Returns `true` if the specified face is present in the set.
    ///
    /// # Example
    ///
    /// ```
    /// let index = h3o::CellIndex::try_from(0x089283470803ffff)?;
    /// let faces = index.icosahedron_faces();
    /// assert!(faces.contains(h3o::Face::try_from(7)?));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn contains(self, face: Face) -> bool {
        let offset = u8::from(face);
        self.0 & (1 << u32::from(offset)) != 0
    }

    /// Returns the contained faces.
    ///
    /// # Example
    ///
    /// ```
    /// let index = h3o::CellIndex::try_from(0x089283470803ffff)?;
    /// let faces = index.icosahedron_faces().iter().collect::<Vec<_>>();
    /// assert_eq!(faces, vec![h3o::Face::try_from(7)?]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn iter(self) -> impl Iterator<Item = Face> {
        (0..NUM_ICOSA_FACES).filter_map(move |offset| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "bounded by NUM_ICOSA_FACES"
            )]
            ((self.0 >> offset) & 1 == 1).then_some(Face(offset as u8))
        })
    }
}

impl fmt::Display for FaceSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, face) in self.iter().enumerate() {
            if i != 0 {
                write!(f, "-")?;
            }
            write!(f, "{face}")?;
        }
        write!(f, "]")
    }
}

// -----------------------------------------------------------------------------

/// Icosahedron face centers in x/y/z on the unit sphere.
#[rustfmt::skip]
pub static CENTER_POINT: [Vec3d; NUM_ICOSA_FACES] = [
    Vec3d::new( 0.2199307791404606,  0.6583691780274996,  0.7198475378926182),
    Vec3d::new(-0.2139234834501421,  0.1478171829550703,  0.9656017935214205),
    Vec3d::new( 0.1092625278784797, -0.481195157287321,   0.8697775121287253),
    Vec3d::new( 0.7428567301586791, -0.3593941678278028,  0.5648005936517033),
    Vec3d::new( 0.8112534709140969,  0.3448953237639384,  0.472138773641393),
    Vec3d::new(-0.1055498149613921,  0.9794457296411413,  0.1718874610009365),
    Vec3d::new(-0.8075407579970092,  0.1533552485898818,  0.5695261994882688),
    Vec3d::new(-0.2846148069787907, -0.8644080972654206,  0.4144792552473539),
    Vec3d::new( 0.7405621473854482, -0.6673299564565524, -0.0789837646326737),
    Vec3d::new( 0.8512303986474293,  0.4722343788582681, -0.2289137388687808),
    Vec3d::new(-0.7405621473854481,  0.6673299564565524,  0.0789837646326737),
    Vec3d::new(-0.8512303986474292, -0.4722343788582682,  0.2289137388687808),
    Vec3d::new( 0.1055498149613919, -0.9794457296411413, -0.1718874610009365),
    Vec3d::new( 0.8075407579970092, -0.1533552485898819, -0.5695261994882688),
    Vec3d::new( 0.2846148069787908,  0.8644080972654204, -0.4144792552473539),
    Vec3d::new(-0.7428567301586791,  0.3593941678278027, -0.5648005936517033),
    Vec3d::new(-0.811253470914097,  -0.3448953237639382, -0.472138773641393),
    Vec3d::new(-0.2199307791404607, -0.6583691780274996, -0.7198475378926182),
    Vec3d::new( 0.213923483450142,  -0.1478171829550704, -0.9656017935214205),
    Vec3d::new(-0.1092625278784796,  0.481195157287321,  -0.8697775121287253),
];

/// Icosahedron face `ijk` axes as azimuth in rads from face center to vertex 0.
pub static AXES_AZ_RADS_CII: [f64; NUM_ICOSA_FACES] = [
    5.6199582685239395,
    5.7603390817141875,
    0.78021365439343,
    0.4304693639799999,
    6.130269123335111,
    2.692877706530643,
    2.982963003477244,
    3.532912002790141,
    3.494305004259568,
    3.0032141694995382,
    5.930472956509812,
    0.13837848409025486,
    0.4487149470591504,
    0.15862965011254937,
    5.891865957979238,
    2.711123289609793,
    3.294508837434268,
    3.80481969224544,
    3.6644388790551923,
    2.361378999196363,
];

/// Axes of each face's gnomonic plane: the directions, at the face center, of
/// the Class II `x` and `y` axes of its `hex2d` system.
///
/// The plane point `(u, v)` is `CENTER_POINT[face] + u * E1 + v * E2`.
#[rustfmt::skip]
pub static PLANE_AXES: [[Vec3d; 2]; NUM_ICOSA_FACES] = [
    [Vec3d::new(0.40421480869336984, -0.7330894762816367, 0.5469828225804702), Vec3d::new(0.8878292858537911, 0.17067467647108686, -0.4273515110442895)],
    [Vec3d::new(0.9721374115064794, -0.06476823821979244, 0.22528632552240307), Vec3d::new(0.09584151698527477, 0.9868916636293629, -0.1298431664772151)],
    [Vec3d::new(0.5490814303330592, 0.7586196048290544, 0.350721938339208), Vec3d::new(-0.828595970823541, 0.43925791486578825, 0.34710402095445925)],
    [Vec3d::new(-0.2803041479891599, 0.5991800396948612, 0.7499419075177327), Vec3d::new(-0.6079419898954393, -0.7154153424148979, 0.3443652490588267)],
    [Vec3d::new(-0.36983664399785915, -0.32274687375841976, 0.8712378046409415), Vec3d::new(0.4528671578799142, -0.8814089125513394, -0.13427459249178184)],
    [Vec3d::new(-0.4479044493437892, 0.10749984883348682, -0.8875952831999584), Vec3d::new(-0.8878292858537913, -0.17067467647108653, 0.427351511044289)],
    [Vec3d::new(-0.5819727895662966, -0.0502693941559281, -0.8116530417706934), Vec3d::new(-0.0958415169852749, -0.9868916636293629, 0.12984316647721503)],
    [Vec3d::new(-0.48210281972149827, -0.2446448969623839, -0.8412643731948031), Vec3d::new(0.8285959708235409, -0.43925791486578825, -0.34710402095445925)],
    [Vec3d::new(-0.2863114436794785, -0.20700632128770857, -0.935507423896306), Vec3d::new(0.6079419898954393, 0.7154153424148981, -0.3443652490588265)],
    [Vec3d::new(-0.2651756884261971, 0.010631100573831057, -0.9641415010092044), Vec3d::new(-0.45286715787991416, 0.8814089125513396, 0.13427459249178192)],
    [Vec3d::new(0.2863114436794784, 0.20700632128770852, 0.9355074238963061), Vec3d::new(0.6079419898954395, 0.7154153424148981, -0.34436524905882643)],
    [Vec3d::new(0.26517568842619704, -0.01063110057383089, 0.9641415010092044), Vec3d::new(-0.45286715787991433, 0.8814089125513395, 0.13427459249178178)],
    [Vec3d::new(0.44790444934378937, -0.10749984883348687, 0.8875952831999583), Vec3d::new(-0.8878292858537912, -0.17067467647108636, 0.42735151104428915)],
    [Vec3d::new(0.5819727895662967, 0.05026939415592824, 0.8116530417706934), Vec3d::new(-0.09584151698527489, -0.9868916636293629, 0.1298431664772152)],
    [Vec3d::new(0.48210281972149854, 0.24464489696238373, 0.8412643731948031), Vec3d::new(0.8285959708235408, -0.43925791486578836, -0.3471040209544595)],
    [Vec3d::new(0.2803041479891599, -0.5991800396948612, -0.7499419075177327), Vec3d::new(-0.6079419898954393, -0.7154153424148979, 0.3443652490588268)],
    [Vec3d::new(0.3698366439978594, 0.3227468737584194, -0.8712378046409416), Vec3d::new(0.4528671578799139, -0.8814089125513397, -0.13427459249178153)],
    [Vec3d::new(-0.40421480869336934, 0.7330894762816368, -0.5469828225804704), Vec3d::new(0.8878292858537911, 0.17067467647108642, -0.42735151104428926)],
    [Vec3d::new(-0.9721374115064794, 0.06476823821979288, -0.22528632552240307), Vec3d::new(0.09584151698527532, 0.9868916636293629, -0.12984316647721514)],
    [Vec3d::new(-0.5490814303330596, -0.7586196048290543, -0.350721938339208), Vec3d::new(-0.8285959708235409, 0.43925791486578847, 0.34710402095445936)],
];

/// Information to transform into an adjacent face IJK system.
#[derive(Debug, Clone, Copy)]
pub struct FaceOrientIJK {
    /// Face number.
    pub face: Face,
    /// Resolution 0 translation relative to primary face.
    pub translate: CoordIJK,
    /// Number of 60 degree ccw rotations relative to primary face.
    pub ccw_rot60: u8,
}

// indexes for NEIGHBORS table.
/// IJ quadrant NEIGHBORS table direction.
pub const IJ: usize = 1;
/// KI quadrant NEIGHBORS table direction.
pub const KI: usize = 2;
/// JK quadrant NEIGHBORS table direction.
pub const JK: usize = 3;

macro_rules! face_orient_ijk {
    [$face:literal, ($i:literal, $j: literal, $k: literal), $ccw_rot60:literal] => {
        FaceOrientIJK { face: Face($face), translate: CoordIJK::new($i, $j, $k), ccw_rot60: $ccw_rot60 }
    }
}

/// Definition of which faces neighbor each other.
#[rustfmt::skip]
pub static NEIGHBORS: [[FaceOrientIJK; 4]; NUM_ICOSA_FACES] = [
    [
        // Face 0.
        face_orient_ijk!(0, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(4, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(1, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(5, (0, 2, 2), 3), // jk quadrant.
    ], [
        // Face 1.
        face_orient_ijk!(1, (0, 0, 0), 0), // Central face
        face_orient_ijk!(0, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(2, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(6, (0, 2, 2), 3), // jk quadrant.
    ], [
        // Face 2.
        face_orient_ijk!(2, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(1, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(3, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(7, (0, 2, 2), 3), // jk quadrant.
    ], [
        // Face 3.
        face_orient_ijk!(3, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(2, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(4, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(8, (0, 2, 2), 3), // jk quadrant.
    ], [
        // Face 4.
        face_orient_ijk!(4, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(3, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(0, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(9, (0, 2, 2), 3), // jk quadrant.
    ], [
        // Face 5.
        face_orient_ijk!(5,  (0, 0, 0), 0),  // Central face.
        face_orient_ijk!(10, (2, 2, 0), 3),  // ij quadrant.
        face_orient_ijk!(14, (2, 0, 2), 3),  // ki quadrant.
        face_orient_ijk!(0,  (0, 2, 2), 3),  // jk quadrant.
    ], [
        // Face 6.
        face_orient_ijk!(6,  (0, 0, 0), 0), // Central face.
        face_orient_ijk!(11, (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(10, (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(1,  (0, 2, 2), 3)  // jk quadrant.
    ], [
        // Face 7.
        face_orient_ijk!(7,  (0, 0, 0), 0), // Central face.
        face_orient_ijk!(12, (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(11, (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(2,  (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 8.
        face_orient_ijk!(8,  (0, 0, 0), 0), // Central face.
        face_orient_ijk!(13, (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(12, (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(3,  (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 9.
        face_orient_ijk!(9,  (0, 0, 0), 0), // Central face.
        face_orient_ijk!(14, (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(13, (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(4,  (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 10.
        face_orient_ijk!(10, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(5,  (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(6,  (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(15, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 11.
        face_orient_ijk!(11, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(6,  (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(7,  (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(16, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 12.
        face_orient_ijk!(12, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(7,  (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(8,  (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(17, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 13.
        face_orient_ijk!(13, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(8,  (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(9,  (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(18, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 14.
        face_orient_ijk!(14, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(9,  (2, 2, 0), 3), // ij quadrant.
        face_orient_ijk!(5,  (2, 0, 2), 3), // ki quadrant.
        face_orient_ijk!(19, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 15.
        face_orient_ijk!(15, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(16, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(19, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(10, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 16.
        face_orient_ijk!(16, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(17, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(15, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(11, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 17.
        face_orient_ijk!(17, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(18, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(16, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(12, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 18.
        face_orient_ijk!(18, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(19, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(17, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(13, (0, 2, 2), 3), // jk quadrant.
     ], [
        // Face 19.
        face_orient_ijk!(19, (0, 0, 0), 0), // Central face.
        face_orient_ijk!(15, (2, 0, 2), 1), // ij quadrant.
        face_orient_ijk!(18, (2, 2, 0), 5), // ki quadrant.
        face_orient_ijk!(14, (0, 2, 2), 3), // jk quadrant.
    ]
];
