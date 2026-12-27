use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The River Czar has nationalized the river, and floating now takes a permit. The city's lost safe holds the papers to stop him.",
    won: "The river is free again and still runs downhill. The signal took the train: on to Union Station.",
    names: &[
        "Tuber",
        "Slackliner",
        "Drum-Circle",
        "Kayak-Collective",
        "Kombucha",
        "Barefoot",
        "Hammock",
        "Permit-Clerk",
        "Adjunct",
        "Comrade",
        "Organizer",
        "Podcaster",
    ],
    waves: [8, 12, 16],
    minions: 0.35,
    minion: Figure {
        name: "Deputy Crawdad",
        hp: 50,
        bulk: 1.15,
        tall: 1.9,
        pace: 5.2,
        melee: 14,
        gun: false,
        ..SOLDIER
    },
    // He came for the gold in 1858 and will not leave without the safe.
    elite: Figure {
        name: "Prospector's Ghost",
        hp: 550,
        bulk: 1.4,
        tall: 3.6,
        pace: 5.5,
        melee: 32,
        gun: false,
        hover: 0.3,
        ..SOLDIER
    },
    target: Figure {
        name: "Lost Safe",
        tall: 2.4,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    targets: &[
        V(-6., -2.),
        V(-18., 7.),
        V(7., 9.),
        V(18., -1.),
        V(16., -16.),
    ],
    cue: "Find the lost safe!",
    hint: "Walk to every piece of the safe the 1864 flood took",
    boss: Figure {
        name: "The River Czar",
        hp: 7200,
        bulk: 2.6,
        tall: 5.6,
        ..PLAIN.boss
    },
    weakness: (4, "DAM BUSTED!"),
    bosses: &[("The River Czar", V(0., 8.5), 0.)],
    tip: "Fly over the big waves. Step off the bubbles",
    ..PLAIN
};
