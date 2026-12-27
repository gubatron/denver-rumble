use super::*;
// The second part of the 16th Street Mall.
pub(super) const STAGE: Stage = Stage {
    story: "End of the line: the Capitol! The mayor moved the whole problem indoors, and it is hungry.",
    won: "The mayor has been recalled, with full pension. The culture war moves next door, to the Art Museum.",
    names: &[
        "Intern",
        "Consultant",
        "Press-Secretary",
        "Task-Force",
        "Equity-Czar",
    ],
    // Only the last two are used.
    waves: [14, 14, 20],
    first: 2,
    horde: 2.2,
    minions: 0.92,
    minion: Figure {
        name: "Street Zombie",
        hp: 48,
        pace: 3.9,
        melee: 10,
        gun: false,
        ..SOLDIER
    },
    breeds: &[
        ("Tent Zombie", 1.),
        ("Blanket Zombie", 0.85),
        ("Cart Zombie", 1.35),
        ("Sidewalk Zombie", 1.1),
    ],
    // She keeps the passwords where everybody can find them.
    elite: Figure {
        name: "Secretary Jenna Grizwald",
        hp: 750,
        bulk: 1.2,
        tall: 2.7,
        pace: 4.8,
        melee: 24,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Recall Petition",
        hp: 20_000,
        tall: 2.4,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    targets: &[
        V(0., 0.),
        V(-21.5, -8.),
        V(21.5, -8.),
        V(-20., 8.),
        V(20., 8.),
    ],
    cue: "Sign the recall petitions!",
    hint: "Walk into the petitions to sign them and force the mayor out of his office",
    boss: Figure {
        name: "Mayor Mike Johnstoned",
        hp: 7000,
        bulk: 2.,
        tall: 4.5,
        ..PLAIN.boss
    },
    weakness: (3, "VETOED!"),
    bosses: &[("Mayor Mike Johnstoned", V(0., -11.), 0.)],
    tip: "Hide from his speeches, step off the red ribbons and keep the horde behind you",
    ..PLAIN
};
