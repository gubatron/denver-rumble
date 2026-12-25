//! Finished campaigns, kept in this browser to compare the next one with.
use crate::clock;
use rumble_sim::{CAMPAIGN, HZ, Run};
use std::fmt::Write;

pub const KEY: &str = "denver-rumble.runs";
/// Runs to remember, besides the best one.
const KEEP: usize = 20;

/// Oldest first.
pub fn read(saved: Option<String>) -> Vec<Run> {
    saved
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
pub fn best(runs: &[Run]) -> Option<&Run> {
    runs.iter().max_by_key(|r| r.points)
}
/// Remembers a run. Returns false if it was the last one already, as after a lost connection.
pub fn add(runs: &mut Vec<Run>, run: Run) -> bool {
    if runs.last() == Some(&run) {
        return false;
    }
    runs.push(run);
    if runs.len() > KEEP {
        let top = best(runs).copied();
        let old = runs.iter().position(|r| Some(*r) != top).unwrap_or(0);
        runs.remove(old);
    }
    true
}
/// 12345 as 12,345.
pub fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}
/// This run beside the last one and the best one. `runs` ends with this run.
pub fn debrief(runs: &[Run]) -> String {
    let Some((run, before)) = runs.split_last() else {
        return String::new();
    };
    let (last, top) = (before.last(), best(before));
    let verdict = match (last, top) {
        (Some(_), Some(top)) if run.points > top.points => {
            format!("New best, by {}!", grouped(run.points - top.points))
        }
        (Some(last), _) if run.points > last.points => {
            format!("{} more than last time", grouped(run.points - last.points))
        }
        (Some(last), _) if run.points < last.points => {
            format!("{} less than last time", grouped(last.points - run.points))
        }
        (Some(_), _) => "Exactly the same as last time".into(),
        (None, _) => "Your first finished campaign. Beat this one next time.".into(),
    };
    let mut out = format!(
        "<div class=final><strong>{}</strong> points<i>{verdict}</i>",
        grouped(run.points)
    );
    let columns: Vec<_> = [
        ("This run", Some(run)),
        ("Last run", last),
        ("Best before", top),
    ]
    .into_iter()
    .filter_map(|(name, r)| Some((name, r?)))
    .collect();
    out.push_str("<table><tr><th></th>");
    for (name, _) in &columns {
        let _ = write!(out, "<th>{name}</th>");
    }
    let rows: [(&str, fn(&Run) -> String); 5] = [
        ("Points", |r| grouped(r.points)),
        ("Time", |r| clock(r.time * HZ)),
        ("Kills", |r| grouped(r.kills)),
        ("Deaths", |r| grouped(r.deaths)),
        ("Stages won", |r| {
            format!("{} of {}", r.stages.count_ones(), CAMPAIGN.len())
        }),
    ];
    for (name, show) in rows {
        let _ = write!(out, "</tr><tr><td>{name}</td>");
        for (_, r) in &columns {
            let _ = write!(out, "<td>{}</td>", show(r));
        }
    }
    out.push_str("</tr></table></div>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(points: u32) -> Run {
        Run {
            points,
            stages: 1,
            ..Default::default()
        }
    }
    #[test]
    fn numbers_are_grouped_by_thousands() {
        let shown = [0, 999, 1000, 84310, 1234567].map(grouped);
        assert_eq!(shown, ["0", "999", "1,000", "84,310", "1,234,567"]);
    }
    #[test]
    fn a_run_is_compared_with_the_last_and_the_best() {
        let mut runs = read(None);
        assert_eq!(debrief(&runs), "");
        assert!(add(&mut runs, run(5000)));
        assert!(!add(&mut runs, run(5000)), "seen twice");
        assert!(debrief(&runs).contains("first finished"));
        add(&mut runs, run(3000));
        assert!(debrief(&runs).contains("2,000 less than last time"));
        add(&mut runs, run(4000));
        assert!(debrief(&runs).contains("1,000 more than last time"));
        add(&mut runs, run(6500));
        assert!(debrief(&runs).contains("New best, by 1,500!"));
        let saved = serde_json::to_string(&runs).unwrap();
        assert_eq!(read(Some(saved)), runs);
        assert_eq!(read(Some("nonsense".into())), []);
    }
    #[test]
    fn the_best_run_is_never_forgotten() {
        let mut runs = vec![];
        for n in 0..60 {
            add(&mut runs, run(if n == 3 { 9999 } else { n }));
        }
        assert_eq!(runs.len(), KEEP);
        assert_eq!(best(&runs).unwrap().points, 9999);
        assert_eq!(runs.last().unwrap().points, 59);
    }
}
