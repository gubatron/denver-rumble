use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "Every theory is true, and they all share an office under the airport. Pull the master switch and fire the Central Planner.",
    won: "Denver is free! The Planner is unplugged, the mind virus is deleted, and the airport is still under construction.",
    names: &[
        "Comrade",
        "Vice-Planner",
        "Form-Filler",
        "Quota-Clerk",
        "Sub-Committee",
        "Stamp-Holder",
        "Intern",
        "Minute-Taker",
        "Tankie",
        "Grad-Student",
    ],
    waves: [7, 11, 15],
    minions: 0.6,
    // Lizard in a suit, grey alien or gargoyle, whichever its number says.
    minion: Figure {
        name: "Night Shift",
        hp: 65,
        pace: 4.8,
        melee: 10,
        ..SOLDIER
    },
    // The lumberjack legend: a giant fish that slides downhill and eats tourists.
    elite: Figure {
        name: "Slide-Rock Bolter",
        hp: 750,
        bulk: 2.1,
        tall: 3.2,
        pace: 5.6,
        melee: 35,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Master switch",
        hp: 600,
        bulk: 1.5,
        tall: 3.6,
        ..PLAIN.target
    },
    goal: Goal::Hold(22),
    targets: &[V(0., -13.4)],
    cue: "Take the control room!",
    hint: "Stay by the master switch while the virus is deleted",
    boss: Figure {
        name: "The Central Planner",
        hp: 9000,
        bulk: 3.4,
        tall: 8.4,
        ..PLAIN.boss
    },
    weakness: (CHAINSAW, "BUDGET CUT!"),
    bosses: &[("The Central Planner", V(0., -2.), 0.)],
    tip: "Stand in the empty squares, jump the waves and outrun the saucer",
    ..PLAIN
};
