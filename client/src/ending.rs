//! What happens to Denver once the last boss is gone: front pages, one after another.
use rumble_sim::{HZ, Player};
/// How long each front page stays.
const STAY: u32 = 7 * HZ;
struct Page {
    head: &'static str,
    deck: &'static str,
    /// What the squad member in the photo did.
    photo: &'static str,
    more: [(&'static str, &'static str); 2],
}
/// The newsreel voice reads them out, see client/assets/announcer.py.
pub const PAGES: usize = PAPER.len();
const PAPER: [Page; 6] = [
    Page {
        head: "Common sense returns to Denver",
        deck: "Mind virus deleted. Recycle bin emptied twice, to be sure.",
        photo: "found the plug, and pulled it",
        more: [
            (
                "Off switch was labeled OFF",
                "“We had formed a committee to look for it,” says committee.",
            ),
            (
                "Madness ends at noon",
                "Residents asked to return to normal in an orderly way. Most were already there.",
            ),
        ],
    },
    Page {
        head: "Taxes cut!",
        deck: "Local man finds his own money in his own pocket. “I thought it was a rash.”",
        photo: "saw the budget, and brought a chainsaw",
        more: [
            (
                "City thanks a taxpayer",
                "Plumber who paid for everything gets a card. He has framed it, and invoiced for the frame.",
            ),
            (
                "Permit approved in one day",
                "Builder faints. The house is finished before he wakes up.",
            ),
        ],
    },
    Page {
        head: "Crime gives up, gets a job",
        deck: "Streets so clean that the raccoons have filed a complaint.",
        photo: "asked crime to leave, politely, with rockets",
        more: [
            (
                "Bike left unlocked, still there",
                "Owner returns to find air in the tires and a kind note.",
            ),
            (
                "Car window dies of old age",
                "It was the first in Denver to do so in years. It was 31.",
            ),
        ],
    },
    Page {
        head: "Parents to raise their own children",
        deck: "Experts stunned. “They seem to know the kids’ names.”",
        photo: "will be home for dinner",
        more: [
            (
                "The family is back",
                "Dinner is at six. Grandma is in charge. There is no appeal.",
            ),
            (
                "Manliness is back too",
                "Man fixes fence, opens jar, cries at daughter’s wedding. Admits to the first two.",
            ),
        ],
    },
    Page {
        head: "Science is back: 2 + 2 still 4",
        deck: "Result repeated in a second laboratory. Nobody was offended by it.",
        photo: "checked the numbers, twice",
        more: [
            (
                "Free speech is back",
                "Woman says what she thinks out loud. The sky stays where it was.",
            ),
            (
                "Neighbors disagree, then grill",
                "Two hours of healthy debate. Both changed their minds, and are now on opposite sides again.",
            ),
        ],
    },
    Page {
        head: "Denver is free!",
        deck: "Airport still under construction.",
        photo: "saved the city, and wants a nap",
        more: [
            (
                "Future arrives early",
                "New power plant, faster trains, and somebody filled the pothole. Yes, that one.",
            ),
            (
                "Weather",
                "Sunny, with rising prosperity from the center, drifting slightly right.",
            ),
        ],
    },
];
/// Which front page is up with `left` ticks to go. None once it is time for the score.
pub fn page(left: u32) -> Option<usize> {
    let gone = rumble_sim::FINALE.saturating_sub(left);
    Some((gone / STAY) as usize).filter(|&n| n < PAGES)
}
/// A front page, with somebody from the squad in the photo.
pub fn paper(n: usize, players: &[Player]) -> String {
    let page = &PAPER[n];
    let squad: Vec<_> = players.iter().filter(|p| !p.bot).collect();
    let star = squad.get(n % squad.len().max(1));
    let name = star.map_or("Somebody", |p| &p.name);
    // Plain armor has no portrait, so one of the champions stands in.
    let face = star.map_or(0, |p| usize::from(p.hero)).checked_sub(1);
    let more: String = page
        .more
        .iter()
        .map(|(head, text)| format!("<section><h4>{head}</h4><p>{text}</p></section>"))
        .collect();
    format!(
        "<article><header>The Daily Rumble</header>\
         <small><span>Denver, Colorado</span><span>Common sense edition</span><span>Price: lower</span></small>\
         <h3>{}</h3><h5>{}</h5>\
         <div><figure><i style='--n:{}'></i><figcaption>{name} {}.</figcaption></figure>{more}</div>\
         </article><button id=skip type=button>SKIP TO THE SCORE</button>",
        page.head,
        page.deck,
        face.unwrap_or(n).min(5),
        page.photo,
    )
}
#[test]
fn every_front_page_gets_its_turn_before_the_score() {
    let end = rumble_sim::FINALE;
    let seen: Vec<_> = (0..end).rev().map(|left| page(left + 1)).collect();
    for n in 0..PAGES {
        let up = seen.iter().filter(|p| **p == Some(n)).count();
        assert_eq!(up, STAY as usize);
    }
    assert!(seen.is_sorted_by_key(|p| p.unwrap_or(PAGES)));
    let score = seen.iter().filter(|p| p.is_none()).count();
    assert!(score >= 30 * HZ as usize, "time to read the score");
}
#[test]
fn the_squad_is_in_the_photos() {
    let squad = ["Ann", "Bo"].map(|name| Player {
        name: name.into(),
        hero: 6,
        ..Default::default()
    });
    assert!(paper(0, &squad).contains("Ann found the plug"));
    assert!(paper(1, &squad).contains("Bo saw the budget"));
    assert!(paper(1, &squad).contains("--n:5"));
    for n in 0..PAGES {
        assert!(paper(n, &[]).contains("Somebody"));
    }
}
