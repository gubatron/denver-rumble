use super::Piece;
/// Stands once, centered on x = 0. The avenue is twice as long as other small arenas.
pub(super) const MIDDLE: &[Piece] = &[
    (0., -21., 12., 6., 29),  // The Bluebird
    (0., -13.6, 5., 1., 22),  // queue barrier
    (0., 16.4, 5.6, 2.4, 25), // taco truck
];
/// Repeats at -x. Where two places are named, the one at -x comes first.
pub(super) const PIECES: &[Piece] = &[
    (10.4, -21.4, 7.6, 5., 27),  // Voodoo Doughnut, Pete's Kitchen
    (20.6, -21.4, 12., 5., 27),  // Ogden Theatre, Denver Biscuit Company
    (42.8, -21.4, 17., 5., 27),  // Fillmore Auditorium, Lost Lake and a liquor store
    (56.6, -21.4, 10.4, 5., 27), // 1UP Arcade Bar, dive bar
    (10., -15.6, 2.6, 1.2, 22),  // sofa
    (19.5, -15.6, 3., 1., 22),   // newspaper boxes
    // One lane each way is left for cars. Nobody in it has moved for a while.
    (6.8, -10.5, 4.4, 2., 23),
    (14.4, -10.5, 4.4, 2., 23),
    (22.2, -10.5, 4.4, 2., 23),
    (5.4, 2.4, 4.4, 2., 23),
    (16.8, 2.4, 4.4, 2., 23),
    (8., -4.6, 4.6, 2., 23),    // cruisers
    (17.2, -4.3, 11., 2.6, 25), // the 15L, twice, behind each other
    (17.2, -1.6, 11., 1.8, 22), // stations of the center bus lanes
    (12.5, 8., 4., 1.6, 24),    // bus shelters
    (21., 8., 3., 1.2, 22),     // benches
    (5., 11., 1.4, 1.4, 24),    // phone booths
    (17., 14.4, 4.6, 2., 7),    // parked cars
    (25.2, 16.5, 3.4, 4.6, 25), // check cashing, bail bonds
    (9., 20.4, 2.4, 1.6, 23),   // dumpster
    (17.5, 20.6, 3., 1.3, 22),  // stray trolleys
    // The next blocks, past the side streets.
    (40., -10.5, 4.4, 2., 23),
    (47.6, -10.5, 4.4, 2., 23),
    (55.2, -10.5, 4.4, 2., 23),
    (41., 2.4, 4.4, 2., 23),
    (54.6, 2.4, 4.4, 2., 23),
    (48., -4.3, 11., 2.6, 25),
    (48., -1.6, 11., 1.8, 22),
    (58.8, -4.4, 3.6, 3., 23), // a trench with pipes
    (37.4, -15.8, 1.4, 1.4, 24),
    (48.2, -15.6, 3., 1., 22),
    (57.4, -15.6, 2.6, 1.2, 22),
    (45., 8., 4., 1.6, 24),
    (54., 8., 3., 1.2, 22),
    (38.6, 16.6, 7., 11., 27), // 7-Eleven, motel
    (50., 15.4, 4., 1.4, 23),  // petrol pumps, a heap of tires
    (59., 13.2, 4.6, 2., 7),
    (59., 18.4, 4.6, 2., 7),
    (46.4, 21., 2.4, 1.6, 23), // dumpster
    (53.4, 21., 3., 1.3, 22),  // stray trolleys
];
