use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // The restaurant, its bell tower, the plaza fountain and the taco truck.
    (0., -21.5, 28., 5., 28),
    (0., -20., 6., 6., 30),
    (0., -10.6, 5.6, 5.6, 22),
    (0., -10.6, 1.6, 1.6, 25),
    (0., 4.2, 7., 2.6, 25),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // Divers' cliff and pool on the left, Black Bart's cave and loot on the right.
    (21., -21., 6.4, 4.4, 27),
    (21., -17.2, 6.4, 3.2, 22),
    // Bandstand and sopapilla stand.
    (10.2, -13., 4.6, 3.2, 25),
    // Plaza wall, tables and palm planters.
    (9.8, -7.2, 5.2, 0.9, 22),
    (23.4, -10.6, 3., 1.6, 22),
    (23.6, -7.2, 5.2, 0.9, 22),
    (4.6, -3.4, 3., 1.6, 22),
    (16.6, -7.4, 2.2, 2.2, 22),
    // Parked cars, nose to nose across the bays.
    (10.95, 0.6, 2., 4.6, 23),
    (21.75, 0.6, 2., 4.6, 23),
    (16.35, 5.6, 2., 4.6, 23),
    // Cart return, coach, delivery van and lowrider.
    (6., 10.4, 4.6, 1.8, 22),
    (13.2, 14.8, 8.4, 2.6, 25),
    (24.6, 9.6, 4.6, 2.2, 24),
    (23.2, 16.2, 5.2, 2., 23),
    // Landscape strip along Colfax.
    (5.4, 20.4, 6., 1.8, 5),
    (17.6, 20.4, 6., 1.8, 5),
];
