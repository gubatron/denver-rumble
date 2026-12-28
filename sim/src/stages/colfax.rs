use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The longest avenue in America traded its parking for bus lanes, and traffic has not moved since. The jobless parking meters built a robot. It wants your change.",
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
    waves: [12, 17, 22],
    horde: 1.7,
    minions: 0.78,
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
    // Colfax after midnight.
    breeds: &[
        ("Lady of Colfax", 1.1),
        ("Fent Folder", 0.62),
        ("Lady of the Night", 1.1),
        ("Fent Zombie", 0.75),
        ("Expired Meter", 1.),
        ("Lady of Colfax", 1.),
        ("Fent Folder", 0.7),
    ],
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
        // One bag outside each kind of trouble: arcade, doughnuts, theater, biscuits, slurpees.
        V(-56., -16.6),
        V(-10.4, -16.8),
        V(0., 8.5),
        V(24.8, 4.5),
        V(-46., 17.6),
        V(43., -17.),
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
    weakness: (5, "DEFUNDED!"),
    bosses: &[("Defund-O-Tron", V(0., -7.6), 0.)],
    tip: "Slip between the beams, and hide behind cover when it inhales",
    ..PLAIN
};
