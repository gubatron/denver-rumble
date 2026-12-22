use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -20.4, 26., 7.2, 24), // pavilion terrace
    (0., -17.1, 13., 0.6, 25), // balustrade along its edge
    (0., -14.9, 13., 3.8, 22), // fountain basin below it
    (0., -4.5, 3.2, 3.2, 24),  // tiered fountain in the reflecting pool
    (0., 19.6, 7., 1.4, 22),   // curved seat at the foot of the lawn
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    (9.2, -16.1, 5.4, 1.4, 23), // stairs, upper half
    (9.2, -14.7, 5.4, 1.4, 22), // stairs, lower half
    (2.1, -22., 1.1, 1.1, 28),  // columns that players weave between
    (6.3, -22., 1.1, 1.1, 28),
    (10.6, -22., 1.3, 1.3, 28),
    (12.4, -17.4, 1.2, 1.2, 25), // urn at the terrace corner
    (18.5, -18., 5., 1.4, 23),   // clipped yew
    (24.5, -12.5, 2., 2., 25),   // shade tree
    (5.6, -8.3, 1.2, 5.6, 22),   // box hedges beside the pool
    (5.6, 1.2, 1.2, 5., 22),
    (12.5, -7.5, 3., 3., 24),  // rose garden urn
    (22.8, -5., 1.4, 1.4, 24), // old monuments
    (11.8, 4.2, 5., 1.5, 22),  // fallen cottonwood
    (18.5, 0.6, 3.4, 2.2, 22), // spoil heap and pine boxes by the graves
    (8.8, 8.5, 4., 1.6, 22),   // picnic tables
    (10.5, 14.6, 4.6, 2., 7),
    (17.5, 19., 2., 2., 25),    // shade tree
    (24.5, 14.5, 3.8, 2.8, 25), // tool house and festival stall
];
