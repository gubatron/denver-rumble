use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The museum's biggest sculpture woke up, grew a megaphone and started blaming everyone. Rescue the stolen paintings before it calls them problematic.",
    won: "The sculpture is just art again, and nobody has to apologize. Next: somebody measured the grass at Wash Park.",
    names: &[
        "Comrade",
        "Art-Student",
        "Curator",
        "Performance-Artist",
        "Manifesto",
        "Unpaid-Intern",
        "Conceptualist",
        "Grant-Writer",
        "Poetry-Slammer",
        "Tankie",
    ],
    // A propaganda painting that grew legs. It runs at people and bites.
    waves: [5, 8, 11],
    minions: 0.25,
    minion: Figure {
        name: "Living Painting",
        hp: 40,
        bulk: 1.15,
        tall: 2.1,
        pace: 5.6,
        melee: 10,
        gun: false,
        ..SOLDIER
    },
    // From the legend of the heads that float through the Capitol across the park.
    elite: Figure {
        name: "The Floating Head Gang",
        hp: 500,
        bulk: 1.7,
        tall: 2.6,
        pace: 5.5,
        melee: 28,
        gun: false,
        hover: 0.7,
        ..SOLDIER
    },
    target: Figure {
        name: "Stolen Painting",
        hp: 100,
        bulk: 1.4,
        tall: 3.1,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    goal: Goal::Collect,
    targets: &[
        V(-22., -8.),
        V(-13., 11.5),
        V(6.8, 14.),
        V(21., 8.),
        V(14.5, -12.8),
    ],
    cue: "Save the paintings!",
    hint: "Walk up to each painting to rescue it",
    boss: Figure {
        name: "The Struggle Sessionist",
        hp: 8000,
        bulk: 2.4,
        tall: 5.6,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    weakness: (2, "CANCELLED!"),
    bosses: &[("The Struggle Sessionist", V(0., 5.6), 0.)],
    tip: "Hide from the shouting. When fingers surround you, run out through the gap",
    ..PLAIN
};
