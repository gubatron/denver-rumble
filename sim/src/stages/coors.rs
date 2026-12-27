use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The builders dug up dinosaur bones here. Now the Equalizer is awake, and in its ballpark every game ends in a tie.",
    won: "Extinct again, and somebody finally won. Now the rent is frozen on Larimer Street, and so are the tenants.",
    names: &[
        "Comrade",
        "Benchwarmer",
        "Tankie",
        "Left-Fielder",
        "Far-Left-Fielder",
        "Agitator",
        "Heckler",
        "Podcaster",
        "Free-Agent",
        "Organizer",
        "Bat-Commissar",
        "Barista",
    ],
    waves: [7, 11, 14],
    minions: 0.3,
    // Everybody gets one, whether they want it or not.
    minion: Figure {
        name: "Participation Trophy",
        hp: 40,
        bulk: 0.95,
        tall: 1.8,
        pace: 5.4,
        melee: 12,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "The Crooked Umpire",
        hp: 500,
        bulk: 1.35,
        tall: 2.8,
        pace: 5.,
        melee: 30,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Rigged scoreboard",
        hp: 450,
        bulk: 2.,
        tall: 4.3,
        ..PLAIN.target
    },
    targets: &[V(-20., -6.5), V(0., 11.), V(20., -6.5)],
    cue: "Smash the rigged scoreboards!",
    hint: "Smash the scoreboards so that somebody can win",
    boss: Figure {
        name: "The Equalizer",
        hp: 5400,
        bulk: 2.6,
        tall: 5.,
        ..PLAIN.boss
    },
    weakness: (2, "STRIKE THREE!"),
    bosses: &[("The Equalizer", V(0., -1.), 0.)],
    tip: "Leave its lane, then shoot while it is dizzy. Hide between the bars of the =",
    ..PLAIN
};
