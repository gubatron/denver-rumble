use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The zoo's first bear cub arrived in 1896. He is all grown up, he is freeing the animals, and he wants their union dues.",
    won: "The Liberator is sleeping it off. His last call was to a blue horse with red eyes, out at the airport.",
    names: &[
        "Comrade",
        "Tankie",
        "Zoo-Abolitionist",
        "Face-Painter",
        "Gift-Shop-Striker",
        "Organizer",
        "Churro-Theorist",
        "Unpaid-Intern",
        "Agitator",
        "Balloon-Seizer",
        "Podcaster",
        "Llama-Ally",
    ],
    minions: 0.5,
    // Penguins and flamingos in berets.
    minion: Figure {
        name: "Freed Bird",
        hp: 40,
        bulk: 0.9,
        tall: 1.7,
        pace: 5.,
        melee: 10,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "Strike Captain Strut",
        hp: 560,
        bulk: 1.4,
        tall: 3.7,
        pace: 5.9,
        melee: 30,
        gun: false,
        ..SOLDIER
    },
    target: Figure {
        name: "Cage Key",
        tall: 2.6,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    targets: &[
        V(-28., -18.),
        V(14., 14.),
        V(28., 6.),
        V(-14., -16.),
        V(-6., -6.),
    ],
    cue: "Grab the cage keys!",
    hint: "Walk up to each golden key to lock the cages again",
    boss: Figure {
        name: "The Liberator",
        hp: 10000,
        bulk: 3.2,
        tall: 5.6,
        ..PLAIN.boss
    },
    weakness: (5, "PICNIC'S OVER!"),
    bosses: &[("The Liberator", V(0., -15.5), 0.)],
    tip: "Make him charge into something solid",
    ..PLAIN
};
