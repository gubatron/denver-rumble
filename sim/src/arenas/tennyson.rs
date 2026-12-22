use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // Streetcar on its old track, and the band's stage on West 44th.
    (0., -3., 9., 2.6, 25),
    (0., 14., 5., 3.6, 22),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // North sidewalk: planters by the theater, storefronts that step forward,
    // a parklet, an art tent and a street tree.
    (7.5, -15.5, 3., 1.6, 22),
    (18., -22., 8., 4., 27),
    (16., -14., 6., 2.2, 22),
    (24.5, -14.5, 4., 3., 25),
    (25.5, -19.8, 2., 2., 8),
    // The street: wagons along both curbs, an art tent and a food truck.
    (12., -8.8, 4.6, 2., 23),
    (19.5, -8.8, 4.6, 2., 23),
    (22., -3., 4., 3., 25),
    (14., 2.6, 6.5, 2.6, 25),
    (24., 2.7, 4.6, 2., 23),
    // South side: painted utility box, corner shop, beer garden.
    (6.5, 6.5, 1.8, 1.4, 23),
    (13.5, 14., 9., 6., 25),
    (20.8, 8.5, 2., 2., 8),
    (25., 11.5, 4., 1.6, 16),
    (24., 18.5, 3., 2., 23),
    (12.5, 21., 4., 1.6, 22),
];
