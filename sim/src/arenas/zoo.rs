use super::Piece;
/// Stands once, centered on x = 0.
pub(super) const MIDDLE: &[Piece] = &[
    // Entrance gate.
    (0., -21.4, 16., 3.6, 27),
    // The carousel is round, so three blocks approximate it.
    (0., 0., 8., 3.4, 25),
    (0., 0., 3.4, 8., 25),
    (0., 0., 6.2, 6.2, 25),
    (0., 19.6, 6., 2., 5),
];
/// Repeats at -x.
pub(super) const PIECES: &[Piece] = &[
    // Goat rocks, ticket and snack huts, feed store, topiary.
    (18.5, -20.4, 8., 3.6, 24),
    (10.5, -13., 4.4, 3.2, 25),
    (25.5, -14.5, 3., 4.4, 22),
    (17.5, -8., 5., 2.6, 25),
    (3.5, -10.8, 3., 1.4, 16),
    // Fallen log, meerkat and tortoise yards, lookout rock.
    (25.5, -3., 2.4, 6.4, 23),
    (11.5, -1.5, 3., 5.6, 22),
    (18.5, 3., 3.6, 3.6, 24),
    // Penguin and sea lion pools, zoo shuttles, crocodile sculptures.
    (9.5, 10., 7., 4.4, 22),
    (25., 7.5, 2., 2., 8),
    (19., 11.2, 5.4, 2.2, 24),
    (3.8, 15.6, 4.8, 1.6, 22),
    // Gift stands and bamboo.
    (25.5, 15., 4., 3.2, 25),
    (13.8, 18.6, 5., 1.6, 23),
    (20.5, 19.6, 2., 2., 8),
];
