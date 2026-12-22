use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // The horse: its plinth, then its hind legs.
    (0., -7., 6., 4.4, 22),
    (0., -7., 2.8, 2.2, 26),
    // Gargoyle in a suitcase, stalled airport truck, tunnel hatch.
    (0., -21.6, 3., 2., 22),
    (0., 13., 5.4, 2.2, 24),
    (0., 20., 3., 2.4, 22),
];
/// Repeats at -x. The boulevard's two halves run past the horse on either side.
pub(super) const PIECES: &[Piece] = &[
    // Solar rows and their inverter.
    (19., -8.6, 9., 2.4, 23),
    (19., -3.4, 9., 2.4, 23),
    (19., 1.8, 9., 2.4, 23),
    (26.6, -3.4, 2.2, 3.2, 24),
    // Inbound: shuttle, stranded car, and the kerb with its shelter.
    (10.5, -17.4, 8.4, 2.4, 25),
    (22., -14.6, 4.6, 2., 7),
    (5.6, -21.8, 5., 1., 22),
    (15.5, -21.9, 3.6, 1.6, 22),
    (24.6, -21.4, 5., 2.2, 24),
    // Boulders and spilled luggage by the mound.
    (8.6, -10., 3.2, 2., 22),
    (8., -0.6, 3.6, 1.8, 22),
    // Outbound: guard rail, cars and a baggage train.
    (11.5, 5.8, 8., 0.8, 22),
    (6.4, 9.2, 4.6, 2., 7),
    (17.5, 12.8, 7., 2., 23),
    (24.6, 9., 4.6, 2., 7),
    // Southern solar rows.
    (9.5, 19.4, 9., 2.4, 23),
    (22., 19.4, 9., 2.4, 23),
];
