use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The signal hides in a huge art show under the highway. The art has started keeping people's memories, and it has one very big eye.",
    won: "Everyone remembers where they parked. The next relay is downstream, where the rivers meet.",
    names: &[
        "Docent",
        "Muralist",
        "Zine-Editor",
        "Performance-Art",
        "Grant-Writer",
        "Unpaid-Intern",
        "Collagist",
        "Curator",
        "Found-Object",
        "Mixed-Media",
        "Comrade",
        "Podcaster",
    ],
    waves: [6, 9, 12],
    minions: 0.25,
    // A cheap print of the boss that floats up and bites.
    minion: Figure {
        name: "Bad Copy",
        hp: 40,
        bulk: 1.1,
        tall: 2.2,
        pace: 4.6,
        melee: 10,
        gun: false,
        hover: 0.4,
        ..SOLDIER
    },
    // An instant camera on legs that keeps everybody's old snapshots.
    elite: Figure {
        name: "Deja Vu",
        hp: 450,
        bulk: 1.6,
        tall: 3.9,
        pace: 5.4,
        melee: 30,
        gun: false,
        hover: 0.3,
        ..SOLDIER
    },
    target: Figure {
        name: "Memory Machine",
        tall: 4.2,
        ..PLAIN.target
    },
    goal: Goal::Hold(15),
    targets: &[V(15., -14.)],
    cue: "Take the memories back!",
    hint: "Stay inside the ring until the machine is empty",
    boss: Figure {
        name: "The Lived Experience",
        hp: 4400,
        bulk: 2.4,
        tall: 6.2,
        ..PLAIN.boss
    },
    weakness: (5, "REALITY CHECK!"),
    bosses: &[("The Lived Experience", V(0., 6.5), 0.)],
    tip: "Hide from the eye behind cover. Stay off the portals",
    ..PLAIN
};
