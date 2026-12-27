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
}
pub const ALL: &[Issue] = &[
    Issue::Latte,
    Issue::Shirt,
    Issue::Chant,
    Issue::Petition,
    Issue::Bread,
];
pub fn issue(kind: u8) -> Option<Issue> {
    ALL.get(kind.checked_sub(Issue::Latte as u8)? as usize)
        .copied()
}
pub fn carried(role: Role, id: u32) -> Option<Issue> {
    match role {
        Role::Comrade => Some(ALL[id as usize % 4]),
        Role::Elite(Level::CityPark) => Some(Issue::Bread),
        _ => None,
    }
}
pub const FAN: u32 = 1;
pub const SPLAT: u32 = 2;
pub const LIFE: u32 = 15;
pub const BURST: u32 = 3;
impl Issue {
    pub fn name(self) -> &'static str {
        match self {
            Self::Latte => "an oat-milk latte",
            Self::Shirt => "a mandatory solidarity shirt",
            Self::Chant => "a binding NO vote",
            Self::Bread => "a classified bread roll",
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
        }
    }
}
