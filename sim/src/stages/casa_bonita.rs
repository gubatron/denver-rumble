use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The signal comes from behind the waterfall, where dessert has seized the kitchen. Raise the table flags to call him out, then flatten Comrade Sopapilla.",
    won: "Seconds for everyone, no committee needed. The next relay hides behind a pile of permits on Tennyson Street.",
    names: &[
        "Comrade",
        "Busboy",
        "Line-Cook",
        "Improv-Major",
        "Unpaid-Intern",
        "Table-Hog",
        "Commissar",
        "Free-Refill",
        "Mime",
        "Picketer",
        "Puppeteer",
        "Dine-n-Dash",
    ],
    waves: [7, 11, 15],
    minions: 0.35,
    // Waiters in the gorilla suit of the old floor show. They serve at a run.
    minion: Figure {
        name: "Gorilla Waiter",
        hp: 60,
        bulk: 1.15,
        tall: 2.35,
        pace: 5.3,
        melee: 15,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "Black Bart",
        hp: 520,
        bulk: 1.2,
        tall: 2.7,
        pace: 4.8,
        ..SOLDIER
    },
    target: Figure {
        name: "Flag",
        hp: 100,
        bulk: 1.,
        tall: 3.4,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    // Between the parked cars, on the plaza and out by the avenue.
    targets: &[
        V(-13.6, 8.6),
        V(-13.8, -9.6),
        V(0., 13.),
        V(13.8, -9.6),
        V(13.6, 8.6),
    ],
    cue: "Raise the flags!",
    hint: "Run to each table and raise its flag",
    boss: Figure {
        name: "Comrade Sopapilla",
        hp: 7000,
        bulk: 2.5,
        tall: 4.9,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    // He waits on top of the divers' cliff.
    weakness: (FLAMER, "DEEP FRIED!"),
    bosses: &[("Comrade Sopapilla", V(-21., -20.6), 6.)],
    tip: "Run out of his shadow, then shoot him while he is flat",
    ..PLAIN
};
