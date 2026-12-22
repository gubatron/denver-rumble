use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // Street clock, horse and carriage, and the hedge under the big sign.
    (0., -1., 2.6, 2.6, 22),
    (0., 11., 6.4, 1.8, 23),
    (0., -12.5, 6., 1.3, 22),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // The Victorian block. Its ends are the corners of 14th and 15th.
    (14.2, -22.2, 28.4, 3.6, 30),
    // Restaurant patios: umbrella tables behind a low hedge.
    (9.2, -15.6, 3.4, 3.4, 25),
    (16.2, -15.6, 3.4, 3.4, 25),
    (12.7, -11.3, 8., 1.2, 22),
    (23.6, -15.5, 5., 1.6, 5),
    (25.6, -8.4, 3., 1.6, 23),
    // Glass dining room in the street, with a trough and a flower stand inside it.
    (19., -2.5, 6.4, 3.6, 25),
    (7.2, -4., 1.4, 5., 22),
    (26.8, 4., 1.6, 4.2, 23),
    (10.5, 4.6, 4., 2.4, 24),
    (18.8, 8.6, 5.2, 1.6, 5),
    // South pavement.
    (25., 14.6, 3.4, 3.4, 25),
    (8.5, 16.4, 5., 1.6, 5),
    (15.4, 17.4, 2., 2., 8),
    (21.2, 20.4, 6., 1.2, 22),
    (3.6, 20.4, 3., 1.6, 23),
];
