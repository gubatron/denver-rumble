use super::Piece;
/// Terraces, the point where the rivers meet, and the parapets of the footbridge.
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -19.2, 12., 2.6, 23),
    (0., -16.7, 12., 2.4, 22),
    (0., -6.2, 4., 2.4, 23),
    (0., 12., 9., 0.8, 22),
    (0., 16.2, 9., 0.8, 22),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // Footbridge over each river.
    (18.1, -11.5, 0.8, 8., 22),
    (22.3, -11.5, 0.8, 8., 22),
    // Boulders in the water.
    (9., -6.8, 3., 2.2, 23),
    (3.7, 4.5, 2.4, 2., 23),
    // Kayak rack and rental hut.
    (12.3, 2.6, 5., 1.6, 24),
    (25.5, 2., 5., 4., 25),
    // Pump house, climbing boulder and prairie bed around the plaza.
    (26., -21.2, 4.5, 3.4, 26),
    (13.8, -18.8, 4., 3., 25),
    (9., -12.7, 4., 1.5, 22),
    // South bank: seat wall, tree, tubes, rafts, a table and a gabion.
    (8.7, 17., 1.4, 7., 22),
    (16.6, 11.5, 2., 2., 8),
    (17.4, 19.6, 3., 2.2, 22),
    (24.6, 16., 4.6, 2.2, 23),
    (21.4, 7.6, 4., 1.6, 16),
    (27., -6., 2., 4., 22),
];
