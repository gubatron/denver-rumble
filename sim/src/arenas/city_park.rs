use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // The electric fountain out in the lake, then the sound desk on the lawn.
    (0., -11., 5., 5., 22),
    (0., 8.5, 4.6, 3., 24),
    (0., 19., 7., 1.4, 22),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // Ferril Lake: swan boats, goose islands and the rental dock. Water is flat.
    (9., -14.5, 3.4, 1.8, 23),
    (14.6, -8., 1.8, 3.4, 23),
    (6.6, -19.8, 4.6, 2., 22),
    (21.6, -13.5, 4.2, 3.4, 25),
    (15.8, -20., 3.4, 1.8, 23),
    // Low walls along the promenade.
    (6.4, -3.6, 5.4, 1., 22),
    (19.4, -3.6, 5.4, 1., 22),
    (26., -5., 2., 2., 8),
    // The jazz lawn: trucks, tents, tables and speaker stacks.
    (17., 5., 6.4, 2.6, 25),
    (26.4, 11., 2.6, 6.4, 25),
    (8., 3.2, 4., 1.6, 16),
    (10.4, 12.2, 4., 3., 15),
    (5.4, 14.4, 2., 2., 17),
    (17.6, 12.6, 1.8, 1.8, 24),
    (24.6, 2.6, 2., 2., 8),
    (14.4, 18.6, 6., 1.4, 22),
    (22., 18.4, 4., 1.6, 16),
];
