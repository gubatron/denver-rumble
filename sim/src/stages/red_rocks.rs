use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The woke mind virus is on the air, and it is coming from the stage. Smash the speakers and pull the plug on DJ Marx.",
    won: "The signal was only a relay. The next one is behind a waterfall, at Casa Bonita.",
    names: &[
        "Comrade",
        "Tankie",
        "Commissar",
        "Vanguard",
        "Agitator",
        "Organizer",
        "Trust-Fund",
        "Podcaster",
        "Useful-Idiot",
        "Grad-Student",
        "Manifesto",
        "Barista",
    ],
    // The headless ghost of Red Rocks legend. She runs people down with a hatchet.
    elite: Figure {
        name: "Hatchet Lady",
        hp: 500,
        bulk: 1.15,
        tall: 2.3,
        pace: 5.7,
        melee: 35,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Speaker",
        ..PLAIN.target
    },
    cue: "Smash the speakers!",
    hint: "Smash the speakers to cut the signal",
    boss: Figure {
        name: "DJ Marx",
        ..PLAIN.boss
    },
    weakness: (3, "RECORD SCRATCH!"),
    bosses: &[("DJ Marx", V(0., -17.), 1.18)],
    ..PLAIN
};
