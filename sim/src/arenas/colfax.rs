use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -21., 12., 6., 29),  // The Bluebird
    (0., -13.6, 5., 1., 22),  // queue barrier
    (0., 4.2, 11., 2.6, 25),  // the 15 bus
    (0., 16.4, 5.6, 2.4, 25), // taco truck
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    (21.5, -21.7, 9., 4.6, 26),  // dive bar, liquor store
    (13.5, -21.4, 2.4, 1.6, 23), // dumpster
    (10., -15.6, 2.6, 1.2, 22),  // sofa
    (19.5, -15.6, 3., 1., 22),   // newspaper boxes
    (14.4, -10.6, 4.6, 2., 7),   // parked cars
    (22.8, -10.7, 5.4, 2.2, 24), // vans
    (8., -4.6, 4.6, 2., 23),     // cruisers
    (16., -2.4, 5., 1., 22),     // road works
    (24.2, -3.4, 3.6, 3., 23),   // concrete pipes
    (12.5, 8., 4., 1.6, 24),     // bus shelters
    (21., 8., 3., 1.2, 22),      // benches
    (5., 11., 1.4, 1.4, 24),     // phone booths
    (17., 14.4, 4.6, 2., 7),     // parked cars
    (25.2, 16.5, 3.4, 4.6, 25),  // check cashing, bail bonds
    (9., 20.4, 2.4, 1.6, 23),    // dumpster
    (17.5, 20.6, 3., 1.3, 22),   // stray trolleys
];
