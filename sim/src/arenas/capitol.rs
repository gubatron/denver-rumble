use super::Piece;
/// Stands once. Only the campaign comes here.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -19.5, 13., 6., 26), // the grand staircase
    (0., 18.5, 7., 2., 22),   // visitor desk
];
/// Repeats at -x. The star under the dome stays open for the mayor.
pub(super) const PIECES: &[Piece] = &[
    // Columns that carry the dome, and two by the wall.
    (9.5, -9.5, 2.2, 2.2, 28),
    (9.5, 8.5, 2.2, 2.2, 28),
    (19., -20.6, 2.2, 2.2, 28),
    // Desks that somebody carried out of the chamber.
    (15.5, -15., 6., 1.6, 22),
    (16.5, -10.5, 6., 1.6, 22),
    // Tents.
    (25., -14., 3.4, 3.2, 23),
    (16.5, -2.5, 3.4, 3.2, 23),
    (15.5, 6.5, 3.4, 3.2, 23),
    (24.5, 11., 3.4, 3.2, 23),
    // Statues.
    (24.5, -5., 2., 2., 24),
    (17.5, 13.5, 2., 2., 24),
    // Benches, then shopping carts.
    (22.5, 3., 4.4, 1.3, 22),
    (10., 16.5, 4.4, 1.3, 22),
    (22.5, 19., 5., 2., 22),
];
