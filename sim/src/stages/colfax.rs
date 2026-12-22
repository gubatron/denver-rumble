use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "Somebody defunded everything on Colfax and built a robot from what was left. It runs on spare change, and it wants yours.",
    won: "Defund-O-Tron is out of order, and so are the parking meters. Follow the honking to City Park.",
    names: &[
        "Comrade",
        "Tankie",
        "Agitator",
        "Slam-Poet",
        "Rent-Striker",
        "Vape-Commissar",
        "Bass-Player",
        "Zine-Editor",
        "Couch-Surfer",
        "Barista",
    ],
    waves: [8, 12, 15],
    minions: 0.35,
    minion: Figure {
        name: "Expired Meter",
        hp: 34,
        bulk: 0.85,
        tall: 2.2,
        pace: 4.4,
        melee: 9,
        gun: false,
        ..SOLDIER
    },
    // Legend: he guards a stash of cash in the steam tunnels under the Capitol.
    elite: Figure {
        name: "Henry of the Steam Tunnels",
        hp: 540,
        bulk: 1.3,
        tall: 2.6,
        pace: 5.2,
        melee: 35,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Henry's Cash",
        bulk: 1.2,
        tall: 1.7,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    targets: &[
        V(-20., 4.5),
        V(-20., -7.5),
        V(20., -7.5),
        V(20., 4.5),
        V(0., 8.5),
    ],
    cue: "Grab Henry's cash!",
    hint: "Walk over each bag of cash before the robot finds it",
    boss: Figure {
        name: "Defund-O-Tron",
        hp: 12000,
        bulk: 2.3,
        tall: 6.2,
        ..PLAIN.boss
    },
    bosses: &[("Defund-O-Tron", V(0., -7.6), 0.)],
    tip: "Slip between the beams, and hide behind cover when it inhales",
};
