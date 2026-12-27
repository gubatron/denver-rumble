//! Campaign weapons share the trace and hit identifiers. No extra wire fields.
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Issue {
    Latte = 40,
    Shirt,
    Chant,
    Petition,
    Bread,
    Gold,
    Staple,
    Saucer,
    Stamp,
}
pub const ALL: &[Issue] = &[
    Issue::Latte,
    Issue::Shirt,
    Issue::Chant,
    Issue::Petition,
    Issue::Bread,
    Issue::Gold,
    Issue::Staple,
    Issue::Saucer,
    Issue::Stamp,
];
pub fn issue(kind: u8) -> Option<Issue> {
    ALL.get(kind.checked_sub(Issue::Latte as u8)? as usize)
        .copied()
}
pub fn carried(role: Role, id: u32) -> Option<Issue> {
    match role {
        Role::Comrade => Some(ALL[id as usize % 4]),
        Role::Elite(Level::CityPark) => Some(Issue::Bread),
        Role::Elite(Level::CasaBonita) => Some(Issue::Gold),
        Role::Minion(Level::Underground) => {
            Some([Issue::Staple, Issue::Saucer, Issue::Stamp][id as usize % 3])
        }
        _ => None,
    }
}
pub const FAN: u32 = 1;
pub const SPLAT: u32 = 2;
pub const FAN_LIFE: u32 = 20;
pub const LIFE: u32 = 15;
pub const BURST: u32 = 3;
impl Issue {
    pub fn name(self) -> &'static str {
        match self {
            Self::Latte => "an oat-milk latte",
            Self::Shirt => "a mandatory solidarity shirt",
            Self::Chant => "a binding NO vote",
            Self::Bread => "a slice of classified toast",
            Self::Gold => "a mandatory gratuity",
            Self::Staple => "an industrial staple",
            Self::Saucer => "an unlicensed flying saucer",
            Self::Stamp => "a stone veto stamp",
            Self::Petition => "a recall petition",
        }
    }
    /// Hold the aim still before release, including at point blank.
    pub fn progress(self, left: f32) -> f32 {
        let u = ((10. - left) / 7.).clamp(0., 1.);
        match self {
            Self::Petition => (u * 1.75).min((1. - u) * 7. / 3.),
            Self::Shirt => u * u,
            Self::Chant => u.sqrt(),
            Self::Bread => u * (1.5 - 0.5 * u),
            Self::Latte => u,
            Self::Gold => u * (2. - u),
            Self::Staple => ((u - 0.42) / 0.58).clamp(0., 1.),
            Self::Saucer => u + (u * std::f32::consts::TAU).sin() * 0.15,
            Self::Stamp => 1. - (1. - u) * (1. - u) * (1. - u),
        }
    }
}

/// Contact attacks used to report a rifle kill. Keep their existing models,
/// cadence and reach, and send only a cause in the existing hit byte.
const CONTACT: u8 = 64;
use Level::*;
use Role::{Elite, Minion};
const BLOWS: &[(Role, &str)] = &[
    (Elite(RedRocks), "a backstage hatchet"),
    (Minion(CasaBonita), "a gorilla's service charge"),
    (Minion(Tennyson), "a zoning violation"),
    (Elite(Tennyson), "a final curtain call"),
    (Minion(MeowWolf), "a bad photocopy"),
    (Elite(MeowWolf), "a repeat offense"),
    (Minion(Confluence), "a deputy's pincers"),
    (Elite(Confluence), "a prospector's pickaxe"),
    (Minion(Denver), "an oversized carry-on"),
    (Elite(Denver), "a late checkout"),
    (Minion(Coors), "a participation trophy"),
    (Elite(Coors), "a rigged strikeout"),
    (Minion(Larimer), "a compulsory snow day"),
    (Elite(Larimer), "a soapbox pitch"),
    (Minion(Mall), "a municipal scooter"),
    (Elite(Mall), "a fare punch"),
    (Minion(Capitol), "a sidewalk veto"),
    (Minion(Capitol), "a blanket ban"),
    (Minion(Capitol), "a cart collision"),
    (Minion(Capitol), "a walking ordinance"),
    (Elite(Capitol), "a recall stamp"),
    (Minion(ArtMuseum), "a hostile frame"),
    (Elite(ArtMuseum), "a double headbutt"),
    (Minion(WashPark), "a plastic beak"),
    (Elite(WashPark), "a canoe paddle"),
    (Minion(Cheesman), "a bone to pick"),
    (Elite(Cheesman), "a cemetery shovel"),
    (Minion(Colfax), "a handbag swing"),
    (Minion(Colfax), "a closing argument"),
    (Minion(Colfax), "a filibuster"),
    (Minion(Colfax), "a motion to adjourn"),
    (Minion(Colfax), "an expired meter"),
    (Elite(Colfax), "a tunnel wrench"),
    (Minion(CityPark), "a surveillance peck"),
    (Minion(Zoo), "a flamingo kick"),
    (Minion(Zoo), "a penguin belly slide"),
    (Elite(Zoo), "an ostrich strike"),
    (Minion(Airport), "a baggage cart"),
    (Elite(Airport), "a gargoyle's talons"),
    (Minion(Underground), "a management claw"),
    (Minion(Underground), "an alien handshake"),
    (Minion(Underground), "a stone fist"),
    (Elite(Underground), "a mountain-sized bite"),
];
pub fn contact(role: Role, id: u32) -> Option<u8> {
    let variant = match role {
        Minion(Capitol) => id % 4,
        Minion(Colfax) => [0, 1, 2, 3, 4, 0, 1][id as usize % 7],
        Minion(Zoo) => u32::from(id % 3 != 0),
        Minion(Underground) => id % 3,
        _ => 0,
    };
    let first = BLOWS.iter().position(|(r, _)| *r == role)?;
    Some(CONTACT + first as u8 + variant as u8)
}
pub fn cause(kind: u8) -> Option<&'static str> {
    if let Some(w) = issue(kind) {
        return Some(w.name());
    }
    BLOWS
        .get(kind.checked_sub(CONTACT)? as usize)
        .map(|(_, name)| *name)
}
#[test]
fn every_ordinary_enemy_has_its_own_attack() {
    let mut observed = std::collections::HashSet::new();
    for l in CAMPAIGN.into_iter().chain([Level::Capitol]) {
        for role in [Role::Comrade, Minion(l), Elite(l)] {
            if role == Minion(l) && stage(l).minions == 0. {
                continue;
            }
            let f = role.figure();
            for id in 0..12 {
                let shot = carried(role, id);
                let blow = contact(role, id);
                assert_eq!(shot.is_some(), f.gun, "{role:?}");
                assert_eq!(blow.is_some(), f.melee > 0, "{role:?}");
                assert!(shot.is_some() || blow.is_some());
                if let Some(w) = shot {
                    assert_eq!(issue(w as u8), Some(w));
                    observed.insert(w.name());
                }
                if let Some(k) = blow {
                    assert_eq!(BLOWS[(k - CONTACT) as usize].0, role);
                    observed.insert(cause(k).unwrap());
                }
            }
        }
        for role in [Role::Soldier, Role::Boss(l), Role::Target(l)] {
            assert_eq!(carried(role, 1), None);
            assert_eq!(contact(role, 1), None);
        }
    }
    assert_eq!(observed.len(), ALL.len() + BLOWS.len());
}
