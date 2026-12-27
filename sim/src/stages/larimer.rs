use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "They froze the rent on Larimer Street, and then the rent froze back. Keep the last heater burning and thaw the block.",
    won: "The rent has thawed. Now a free bus has gone wild on the 16th Street Mall. Do not get in.",
    names: &[
        "Roommate",
        "Subletter",
        "Couch-Surfer",
        "Rent-Striker",
        "Loft-Commune",
        "Tenant-Union",
        "Barista",
        "Tankie",
        "Podcaster",
        "Agitator",
    ],
    waves: [7, 10, 13],
    minions: 0.35,
    // A snowman with opinions.
    minion: Figure {
        name: "Snowcialist",
        hp: 60,
        bulk: 1.1,
        tall: 2.2,
        pace: 5.,
        melee: 16,
        gun: false,
        ..SOLDIER
    },
    // The soap racket really was famous here in the 1890s. He is nobody in particular.
    elite: Figure {
        name: "Soap Salesman",
        hp: 550,
        bulk: 1.2,
        tall: 2.6,
        pace: 4.8,
        melee: 20,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Heater",
        // Nobody should shoot it to pieces before the squad gets there.
        hp: 20_000,
        tall: 4.2,
        ..PLAIN.target
    },
    goal: Goal::Hold(25),
    targets: &[V(0., 6.)],
    cue: "Hold the last heater!",
    hint: "Stay in the warm circle until the street thaws",
    boss: Figure {
        name: "The Rent Freezer",
        hp: 7600,
        bulk: 2.5,
        tall: 5.4,
        ..PLAIN.boss
    },
    weakness: (FLAMER, "RENT THAWED!"),
    bosses: &[("The Rent Freezer", V(0., -7.), 0.)],
    tip: "Sidestep the ice and stay between the lanes",
    ..PLAIN
};
