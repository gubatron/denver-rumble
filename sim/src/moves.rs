//! One signature move for each champion: different to look at, equally deadly.
use super::HZ;

pub struct Move {
    pub name: &'static str,
    /// What it does, for the champion screen.
    pub hint: &'static str,
    /// What the kill feed says became of the victim.
    pub fate: &'static str,
}
/// In the order of `HEROES`. The names use only letters that `render::lettering` can draw.
pub const MOVES: [Move; super::HEROES.len()] = [
    Move {
        name: "RAPID UNSCHEDULED DISASSEMBLY",
        hint: "Calls back a giant steel rocket. It lands on them, technically.",
        fate: "disassembled",
    },
    Move {
        name: "BRAIN PARASITES",
        hint: "Ten starving brains with teeth. Each eats a head, grows, and comes back for another.",
        fate: "brain-wormed",
    },
    Move {
        name: "THREE-HOUR KETTLEBELL",
        hint: "Swings a kettlebell the size of a fridge. It's entirely possible.",
        fate: "kettlebelled",
    },
    Move {
        name: "FACTS DON'T CARE",
        hint: "Fires facts at four times normal speed, straight through walls and feelings.",
        fate: "fact-checked",
    },
    Move {
        name: "LOBSTER HIERARCHY",
        hint: "Giant lobsters charge in every direction, shoulders back. Everyone else ranks lower.",
        fate: "outranked by lobsters",
    },
    Move {
        name: "¡AFUERA!",
        hint: "Throws a chainsaw the size of a car. The chainsaw comes back. They don't.",
        fate: "¡afuera!",
    },
];
/// `Shot.kind` and `Player.hit_weapon` of a move are this plus the champion, counted from one.
pub const MOVE: u8 = 20;
pub const ROCKET: u8 = MOVE + 1;
pub const BRAIN: u8 = MOVE + 2;
pub const KETTLEBELL: u8 = MOVE + 3;
pub const FACT: u8 = MOVE + 4;
pub const LOBSTER: u8 = MOVE + 5;
pub const AFUERA: u8 = MOVE + 6;
/// The move behind a `Shot.kind` or `Player.hit_weapon`.
pub fn signature(kind: u8) -> Option<&'static Move> {
    MOVES.get(usize::from(kind.checked_sub(MOVE + 1)?))
}
/// `Player.charge` at which the move is ready.
pub const READY: u8 = 100;
/// How long a player waits for a full charge without any kills.
pub const CHARGE: u32 = 60 * HZ;
/// How much of that wait each kill saves.
pub const KILL_CHARGE: u32 = 8 * HZ;
/// The steel rocket's fall, then how long its wreck stays in sight.
pub const DESCENT: u32 = 36;
pub const WRECKAGE: u32 = 45;
/// What facts say as they fly, by `Shot.style`.
pub const FACTS: [&str; 8] = [
    "FACT",
    "LOGIC",
    "WRONG",
    "OKAY SO",
    "DEBATE ME",
    "SOURCE",
    "FALSE",
    "Q.E.D.",
];

#[test]
fn every_champion_has_a_move() {
    assert_eq!(signature(ROCKET).unwrap().fate, "disassembled");
    assert_eq!(signature(AFUERA).unwrap().name, "¡AFUERA!");
    assert!(
        [0, super::SAW, MOVE, AFUERA + 1]
            .iter()
            .all(|&k| signature(k).is_none())
    );
}
