use super::*;
pub(super) const STAGE: Stage = Stage {
    story: "The trains run on party time now, which means never. Fix the departures board, then punch the People's Conductor's ticket.",
    won: "All aboard! Next stop is Coors Field, where something under the pitcher's mound just woke up.",
    names: &[
        "Comrade",
        "Fare-Dodger",
        "Stowaway",
        "Tankie",
        "Quiet-Car",
        "Layover",
        "Agitator",
        "Barista",
        "Delayed",
        "Union-Rep",
        "Podcaster",
        "Standby",
    ],
    minions: 0.3,
    // Suitcases that waited so long that they grew legs, and teeth.
    minion: Figure {
        name: "Lost Luggage",
        hp: 40,
        bulk: 0.95,
        tall: 1.5,
        pace: 5.4,
        melee: 12,
        gun: false,
        ..SOLDIER
    },
    // The ghost of the hotel next door. She floats, and it gets cold around her.
    elite: Figure {
        name: "The Lady of Room 320",
        hp: 500,
        bulk: 1.3,
        tall: 3.,
        pace: 4.8,
        melee: 28,
        gun: false,
        hover: 0.8,
        ..SOLDIER
    },
    target: Figure {
        name: "Departures board",
        // Nobody can shoot it once it has to be held, so nobody should before.
        hp: 90_000,
        bulk: 2.4,
        tall: 5.2,
        ..PLAIN.target
    },
    goal: Goal::Hold(18),
    targets: &[V(0., 1.5)],
    cue: "Make the trains run on time!",
    hint: "Stay in the circle until every train is on time",
    boss: Figure {
        name: "The People's Conductor",
        hp: 3800,
        bulk: 2.5,
        tall: 6.2,
        melee: 25,
        ..PLAIN.boss
    },
    // On the rails that `server/src/game/stages/union_station.rs` runs him along.
    weakness: (5, "DERAILED!"),
    bosses: &[("The People's Conductor", V(0., -11.5), 0.)],
    tip: "Stay off his rails. Leave the lane or fly over the ghost train",
    ..PLAIN
};
