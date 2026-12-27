use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "This park used to be a cemetery, and most of the graves were never moved. Now somebody down there wants the means of production back.",
    won: "Karl rests in peace, and his bills stay unpaid. The next signal is flashing in neon, on Colfax.",
    names: &[
        "Comrade",
        "Tankie",
        "Seance-Medium",
        "Goth-Commissar",
        "Grave-Organizer",
        "Late-Capitalist",
        "Ghost-Writer",
        "Poetry-Major",
        "Crypt-Commie",
        "Podcaster",
    ],
    waves: [6, 9, 12],
    minions: 0.5,
    minion: Figure {
        name: "Rent-Free Skeleton",
        hp: 28,
        bulk: 0.9,
        tall: 2.,
        pace: 4.4,
        melee: 8,
        gun: false,
        ..SOLDIER
    },
    // True: the man paid to move the graves was a crook. This one is nobody in particular.
    elite: Figure {
        name: "The Undertaker",
        hp: 440,
        bulk: 1.2,
        tall: 2.6,
        pace: 5.4,
        melee: 28,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Lantern Circle",
        bulk: 1.2,
        tall: 2.4,
        ..PLAIN.target
    },
    goal: Goal::Hold(15),
    targets: &[V(0., 9.)],
    cue: "Hold the circle of lanterns!",
    hint: "Stay inside the lantern circle until every light burns",
    boss: Figure {
        name: "The Ghost of Karl",
        hp: 5000,
        bulk: 2.,
        tall: 5.8,
        ..PLAIN.boss
    },
    // He comes up where the squad just held the circle.
    weakness: (FLAMER, "EXORCISED!"),
    bosses: &[("The Ghost of Karl", V(0., 9.), 1.1)],
    tip: "Leave the circles and jump over his chains",
    ..PLAIN
};
