use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "Three giant garden gnomes have seized the homeowners' association. Now even fun needs a permit, and the permit office is closed.",
    won: "The meeting is adjourned and the grass may grow. But something is digging its way out at Cheesman Park.",
    names: &[
        "Comrade",
        "Block-Captain",
        "Lawn-Informant",
        "Hall-Monitor",
        "Bylaw",
        "Subcommittee",
        "Kombucha-Commissar",
        "Slackliner",
        "Drum-Circle",
        "Agitator",
    ],
    // Plastic lawn flamingos, called up to serve.
    minions: 0.3,
    minion: Figure {
        name: "Lawn Flamingo",
        hp: 45,
        bulk: 1.,
        tall: 2.2,
        pace: 5.7,
        melee: 12,
        gun: false,
        ..SOLDIER
    },
    // From the Smith Lake legend. He is only passing through, so mind the bow.
    elite: Figure {
        name: "The Canoe Ghost",
        hp: 500,
        bulk: 1.6,
        tall: 2.7,
        pace: 5.8,
        melee: 32,
        gun: false,
        hover: 0.35,
        ..SOLDIER
    },
    target: Figure {
        name: "Violation Sign",
        hp: 450,
        bulk: 1.8,
        tall: 3.3,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    goal: Goal::Smash,
    targets: &[V(-9., -11.), V(20., -7.5), V(-19., 8.5), V(1., 17.)],
    cue: "Smash the signs!",
    hint: "Smash the signs. Fun is legal again",
    // They come close, where guns hurt most, so all three together are as tough as
    // one ordinary boss that stays away.
    boss: Figure {
        name: "The HOA Politburo",
        hp: 3000,
        bulk: 2.1,
        tall: 4.9,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    weakness: (CHAINSAW, "HEDGE TRIMMED!"),
    bosses: &[
        ("Chairman", V(0., 0.), 0.),
        ("Treasurer", V(-12.5, 1.), 0.),
        ("Secretary", V(12.5, 1.), 0.),
    ],
    tip: "Jump the water and dodge the mower. Fewer gnomes are faster gnomes",
    ..PLAIN
};
