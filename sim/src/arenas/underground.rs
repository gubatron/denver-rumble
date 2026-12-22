use super::Piece;
/// Stands once. Nobody plays team matches down here, so the halves may differ.
pub(super) const MIDDLE: &[Piece] = &[
    // Control desk under the map of Denver, then the filing cabinets.
    (0., -20.6, 9., 1.8, 22),
    (0., 15.6, 6., 2., 22),
    // The vat of mind virus on the left, the flying saucer on the right.
    (-23., -12.4, 6.4, 6., 24),
    (23., -12.4, 6.4, 6., 24),
];
/// Repeats at -x. The seal in the middle stays open for the boss.
pub(super) const PIECES: &[Piece] = &[
    // Cloning tubes: lizards on the left, aliens on the right.
    (11., -18.4, 8., 2.2, 25),
    // Columns with banners.
    (18., -21., 2.4, 2.4, 28),
    // Gargoyles around the seal.
    (10., -8.6, 2., 2., 23),
    (10., 5.4, 2., 2., 23),
    // Server racks.
    (17.5, -3.6, 5., 1.4, 24),
    (26.6, 1.4, 2.2, 7., 24),
    // Crates and the baggage carousel of 1995.
    (18., 3.6, 4., 2., 22),
    (15.4, 11.8, 10., 3.4, 22),
    // Baggage carts and a pipe that nobody can turn off.
    (25.4, 18.4, 5., 2.4, 23),
    (10., 20.4, 7., 1.4, 22),
];
