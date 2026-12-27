use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The clock tower counts down to something, and nobody will say what. Bring back its numbers, and never trust a free bus.",
    won: "The Free Ride crashed at the end of the line. Everybody off: this is the Capitol.",
    names: &[
        "Free-Rider",
        "Fare-Dodger",
        "Jaywalker",
        "Pamphleteer",
        "Busker",
        "Loiterer",
        "Mall-Marxist",
        "Tankie",
        "Agitator",
        "Organizer",
    ],
    waves: [7, 10, 13],
    minions: 0.35,
    // Rental scooters that belong to everybody now, and obey nobody.
    minion: Figure {
        name: "Our Scooter",
        hp: 40,
        bulk: 1.,
        tall: 1.7,
        pace: 6.4,
        melee: 14,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "Fare Inspector",
        hp: 550,
        bulk: 1.2,
        tall: 2.6,
        pace: 5.,
        melee: 25,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Number",
        // Nobody should shoot it to pieces before the squad gets there.
        hp: 20_000,
        tall: 2.6,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    // In the open streets, so the way from one to the next is never blocked.
    targets: &[
        V(0., 2.5),
        V(-14.5, -2.5),
        V(14.5, -2.5),
        V(0., 19.),
        V(0., -19.),
    ],
    cue: "Grab the clock's numbers!",
    hint: "Walk into the golden numbers to stop the countdown",
    boss: Figure {
        name: "The Free Ride",
        hp: 3600,
        bulk: 3.4,
        tall: 4.6,
        ..PLAIN.boss
    },
    weakness: (4, "SERVICE CANCELLED!"),
    bosses: &[("The Free Ride", V(0., 2.3), 0.)],
    tip: "Get out of the bus lane and jump when it honks",
    then: Some(Level::Capitol),
    ..PLAIN
};
