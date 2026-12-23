// What one visitor may use, so that nobody can crowd out the others.
use std::time::Instant;

pub enum Verdict {
    Keep,
    Skip,
    Close,
}
/// Held by a connection for as long as it is open.
pub struct Pass;
impl Pass {
    /// Ask before handling a message from the browser.
    pub fn message(&mut self, _now: Instant) -> Verdict {
        Verdict::Keep
    }
}
