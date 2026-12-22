use super::Piece;
// The plaza between the museum buildings. A tall picture frame marks the
// contested middle, the giant broom blocks the north, a name wall the south.
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -17., 5., 2., 25),  // broom head
    (0., -14., 6.4, 4., 22), // dustpan
    (0., 11.5, 8., 1.6, 23), // name wall
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    (4.2, 1., 1.2, 1.2, 26),    // picture frame posts
    (5., -6.5, 2., 2., 23),     // plinth
    (11., -9., 4.8, 2.2, 23),   // plinth of the cow, or her calves
    (18.5, -15., 3.2, 3., 24),  // art crate
    (21.4, -15., 2.4, 2.4, 22), // small crate
    (26.2, -10., 2.6, 2., 26),  // monolith
    (18.5, -5., 5., 1.4, 22),   // sloping bench
    (25., 2.5, 3., 3.6, 25),    // titanium vent
    (10., 5.5, 2.6, 2.6, 22),   // planter
    (16.5, 4., 1.5, 5.4, 22),   // granite wall
    (10., 17.5, 4.4, 1.8, 23),  // paint tube
    (18.5, 15.5, 6., 2.6, 25),  // art truck
    (25.4, 11., 2.6, 2.6, 22),  // planter
    (26., 19., 2.4, 2.4, 22),   // small crate
];
