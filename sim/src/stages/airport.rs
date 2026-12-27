use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The signal comes from under the airport, and a very large blue horse is standing on the door. Find the lost luggage: somebody packed the key.",
    won: "The horse's pedestal opens: stairs down to The Underground!",
    names: &[
        "Gate-Commissar",
        "Baggage-Czar",
        "Lounge-Marxist",
        "Tankie",
        "Boarding-Group-9",
        "Delay-Organizer",
        "Layover-Lenin",
        "Podcaster",
        "Middle-Seat",
        "Grad-Student",
        "Standby-Comrade",
        "Trust-Fund",
    ],
    // What is left of the automatic baggage system still wants to deliver.
    waves: [8, 12, 15],
    minions: 0.35,
    minion: Figure {
        name: "Runaway Cart",
        hp: 50,
        bulk: 1.25,
        tall: 1.5,
        pace: 6.,
        melee: 15,
        gun: false,
        ..SOLDIER
    },
    elite: Figure {
        name: "The Gargoyle",
        hp: 520,
        bulk: 1.5,
        tall: 2.9,
        pace: 5.8,
        melee: 32,
        gun: false,
        hover: 1.1,
        ..SOLDIER
    },
    target: Figure {
        name: "Lost Luggage",
        hp: 100,
        bulk: 1.2,
        tall: 1.9,
        ..PLAIN.target
    },
    goal: Goal::Collect,
    targets: &[
        V(-12.4, 4.2),
        V(12.4, 3.9),
        V(3.6, 16.2),
        V(-11.6, -11.8),
        V(29.5, 4.4),
    ],
    cue: "Find the lost luggage!",
    hint: "Walk up to the glowing suitcases",
    boss: Figure {
        name: "Blucifer Unchained",
        hp: 5400,
        bulk: 3.,
        tall: 6.2,
        ..PLAIN.boss
    },
    // On the pedestal, where the statue was a moment ago.
    weakness: (4, "FLIGHT CANCELLED!"),
    bosses: &[("Blucifer Unchained", V(0., -7.), 1.2)],
    tip: "Leave his lane, jump the stomp, and get behind the red eyes",
    ..PLAIN
};
