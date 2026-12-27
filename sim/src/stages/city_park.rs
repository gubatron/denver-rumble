use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The geese of City Park are surveillance drones, and they have formed a committee. Smash their antenna nests before the vote.",
    won: "The motion to surrender is carried. The minutes say the orders came from the zoo, from somebody very large.",
    names: &[
        "Comrade",
        "Tankie",
        "Birdwatcher",
        "Drum-Circle",
        "Goose-Feeder",
        "Organizer",
        "Slackliner",
        "Podcaster",
        "Note-Taker",
        "Hacky-Sacker",
        "Agitator",
        "Bread-Line",
    ],
    minions: 0.5,
    // A drone the size of a goose. It waddles up and pecks.
    minion: Figure {
        name: "Drone Goose",
        hp: 40,
        bulk: 0.9,
        tall: 1.6,
        pace: 5.2,
        melee: 10,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "Agent Mallard",
        hp: 520,
        bulk: 1.3,
        tall: 2.9,
        pace: 4.8,
        ..SOLDIER
    },
    target: Figure {
        name: "Antenna Nest",
        hp: 550,
        bulk: 2.,
        tall: 3.9,
        ..PLAIN.target
    },
    goal: Goal::Smash,
    targets: &[V(-18., 0.), V(12., -18.), V(12., 6.)],
    cue: "Smash the nests!",
    hint: "Smash the antenna nests to blind the drones",
    boss: Figure {
        name: "The Goose Committee",
        hp: 2500,
        bulk: 2.3,
        tall: 5.4,
        ..PLAIN.boss
    },
    weakness: (3, "GOOSE SEASON!"),
    bosses: &[
        ("Secretary Honk", V(-6.5, 0.6), 0.),
        ("Chairgoose", V(0., -0.8), 0.),
        ("Treasurer Gander", V(6.5, 0.6), 0.),
    ],
    tip: "Leave their lanes, and outrun the spotlight",
    ..PLAIN
};
