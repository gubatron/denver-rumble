use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "Every porch light on Tennyson Street now needs forty permits, and the Zoning Board denies them all. Smash the permit kiosks and overrule the board.",
    won: "Motion carried! The last page of the paperwork names the next relay: a door to other worlds at Meow Wolf.",
    names: &[
        "Comrade",
        "Subcommittee",
        "Bylaw",
        "Petitioner",
        "Slam-Poet",
        "Drum-Circle",
        "Commissar",
        "Kombucha",
        "Quorum",
        "Grad-Student",
        "Agenda-Item",
        "Co-op-Treasurer",
    ],
    waves: [8, 13, 17],
    minions: 0.35,
    // Paperwork that has learned to walk.
    minion: Figure {
        name: "Variance Form",
        hp: 45,
        bulk: 1.1,
        tall: 2.2,
        pace: 5.2,
        melee: 15,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "The Theatre Ghost",
        hp: 480,
        bulk: 1.3,
        tall: 3.,
        pace: 5.,
        melee: 26,
        gun: false,
        hover: 0.7,
        ..SOLDIER
    },
    target: Figure {
        name: "Permit kiosk",
        hp: 600,
        bulk: 1.8,
        tall: 3.4,
        ..PLAIN.target
    },
    goal: Goal::Smash,
    targets: &[V(-19., -5.6), V(0., 8.6), V(19., -5.6)],
    cue: "Smash the kiosks!",
    hint: "Smash the permit kiosks. No appointment needed",
    boss: Figure {
        name: "The Zoning Board",
        hp: 9000,
        bulk: 3.,
        tall: 5.2,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    weakness: (CHAINSAW, "RED TAPE CUT!"),
    bosses: &[("The Zoning Board", V(0., 5.), 0.)],
    tip: "Dodge the stamps, hop over the red tape",
    ..PLAIN
};
