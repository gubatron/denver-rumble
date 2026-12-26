# The campaign

The woke mind virus has taken over Denver, and a squad of Independent Patriots is taking it back. The signal starts at Red Rocks. Every boss leads to the next relay, and all of them lead under the airport.

![The route on a map of Denver](campaign-map.png)

The tone is a tall tale: every conspiracy theory about Denver turns out to be true. Bosses are invented characters. A few are parodies of public figures, under names of their own. Local legends are folklore, and they are marked as such below. "Invented" means we found no legend for that place and made one up.

Each stage: three waves with a mini-boss in the last one, one objective, then the boss. Wash Park and City Park send three bosses. The host can pick any stage in the waiting room. Each stage lives in three files of the same name: who is there (`sim/src/stages`), how the boss fights (`server/src/game/stages`) and how it looks (`client/src/render/stages`). More players meet bigger crowds (+25% of the one-player count for each extra player). Soldiers and minions keep their health. Elites, objectives and bosses gain 75% of their one-player health for each extra player.

| # | Stage | Boss | Local lore |
|---|---|---|---|
| 1 | Red Rocks | DJ Marx | Legend: the Hatchet Lady, a headless ghost with a bloody hatchet, is the mini-boss. A grouchy bearded miner with a bottle also haunts the place [1] |
| 2 | Casa Bonita | Comrade Sopapilla | Black Bart's Cave is a "haunted tunnel" inside the restaurant [2]. Staff and guests tell ghost stories [3] |
| 3 | Tennyson Street | The Zoning Board | Legend: Mary Elitch Long and Helen Bonfils haunt the Elitch Theatre at 38th and Tennyson [4] |
| 4 | Meow Wolf | The Lived Experience | The exhibit's own story has memory storms and memories used as money. Theirs, so only wink at it [5] |
| 5 | Confluence Park | The River Czar | True: the 1864 flood swept away City Hall. A safe with the city's first records is said to be lost with it [6] |
| 6 | Union Station | The People's Conductor | Legend: travellers who died waiting still walk the halls, and the Oxford Hotel nearby has the ghost of room 320 [7] |
| 7 | Coors Field | The Equalizer | True: dinosaur bones were dug up during construction. Myth: a seven-foot triceratops skull [8]. The Equalizer wakes up |
| 8 | Larimer Street | The Rent Freezer | Rumour: tunnels link the old hotels to the Capitol [9]. True: a famous con man joined the City Hall War nearby [10] |
| 9 | 16th St Mall, then the Capitol | The Free Ride, then Mayor Mike Johnstoned | Invented: the clock tower counts down to something. True: a step of the Capitol is marked as one mile above sea level |
| 10 | Art Museum | The Struggle Sessionist | Legend: the heads of the Espinosa brothers float through the Capitol across the park [11] |
| 11 | Wash Park | The HOA Politburo | Legend: Smith Lake boils when people misbehave, and a swimmer who drowned in 1914 circles in his canoe [12] |
| 12 | Cheesman Park | The Ghost of Karl | True: it was a cemetery, and 2,000 to 3,000 bodies are still there [13]. Legend: the hanged man's tree casts no shadow [14] |
| 13 | Colfax Avenue | Defund-O-Tron | Ladies of the night with heavy handbags, and people folded in half. Legend: "Henry" guards a stash of cash in the steam tunnels under the Capitol [11] |
| 14 | City Park | The Goose Committee | Invented: the geese are surveillance drones |
| 15 | Denver Zoo | The Liberator | True: the zoo began with one bear cub given to the mayor [15]. Invented: he is back, and he is enormous |
| 16 | Denver Airport | Blucifer Unchained | True: a piece of the blue horse fell and killed its sculptor, so people call it cursed [16] |
| 17 | The Underground | The Central Planner | Theories: a bunker for the elite, lizard people, aliens, gargoyles, secret murals and a Masonic capstone [16] |

## The Capitol

The 16th Street Mall has two parts. The Free Ride crashes at the end of the line, and the squad walks into the rotunda of the Capitol with its score, weapons and supplies. A horde of zombies has moved in with tents, blankets and shopping carts. Secretary Jenna Grizwald leads the second wave: she keeps her passwords on sticky notes and stamps VOID on whoever stands still. Sign the five recall petitions to bring out Mayor Mike Johnstoned. He hands out hotel keys that explode, gives speeches that knock people over, cuts ribbons and drops tiny homes. When he falls, he is recalled. All of it is satire.

Any stage can have a second part: set `then` in its file in `sim/src/stages` to a level that is in `Level::CAMPAIGN_ONLY`. `breeds` gives a stage several kinds of small enemy, and `horde` makes its crowds bigger.

## The Underground

Enemies come from every theory at once: lizard people in suits, grey aliens, living gargoyles, runaway baggage carts from the airport's failed automatic baggage system, and Colorado's own monsters. The Slide-Rock Bolter is a giant fish that slides down mountains and eats tourists, and Snippy is the horse found dead in the San Luis Valley in 1967 and blamed on flying saucers [17].

Lizard people here are cartoon reptiles from outer space. They never stand for any real group.

## Sources

1. [Denver Gazette](https://www.denvergazette.com/outtherecolorado/2025/10/10/the-story-of-the-hatchet-lady-who-is-said-to-haunt-red-rocks), [303 Magazine](https://303magazine.com/2016/10/red-rocks-paranormal-playground-haunted/)
2. [Wikipedia: Casa Bonita](https://en.wikipedia.org/wiki/Casa_Bonita)
3. [Westword](https://www.westword.com/news/casa-bonita-closed-free-tours-wheaton-novick-11996564/)
4. [5280](https://5280.com/search-for-spirits-at-the-historic-elitch-theatre)
5. [Meow Wolf](https://credits.meowwolf.com/convergence-station/c-street/convergence-station-story-development/)
6. [Denver Public Library](https://history.denverlibrary.org/node/24979), partly from a reader's comment
7. [Denver7](https://www.denver7.com/news/local-news/an-1898-crime-and-the-ghost-story-that-followed-inside-denvers-haunted-oxford-hotel), [Ghost City Tours](https://ghostcitytours.com/denver/haunted-denver/crawford-hotel-haunted/)
8. [CPR News](https://www.cpr.org/2019/09/23/did-they-really-find-dino-bones-under-coors-field-or-is-that-just-denver-urban-myth)
9. [Only In Your State](https://www.onlyinyourstate.com/experiences/denver/beneath-the-streets-of-denver-co)
10. [Confluence Denver](https://www.confluence-denver.com/features/lost_denver_120314.aspx)
11. [CPR News](https://www.cpr.org/2025/10/27/ghosts-hauntings-in-colorado/), [Legends of America](https://www.legendsofamerica.com/co-denverghosts/)
12. [Denverite](https://denverite.com/2024/08/07/wash-park-denver-history/)
13. [Denver Botanic Gardens](https://www.botanicgardens.org/node/28711)
14. [Westword](https://www.westword.com/arts-culture/most-haunted-places-in-denver-colorado-40791264/)
15. [Denver Zoo](https://denverzoo.org/history)
16. [Westword](https://www.westword.com/news/10-wildest-denver-airport-conspiracy-theories-23546794/), [CBS News](https://www.cbsnews.com/news/denver-airport-embraces-conspiracy-theories-amid-renovation), [Mental Floss](https://www.mentalfloss.com/article/61740/5-weird-conspiracy-theories-surrounding-denver-international-airport)
17. [Denver Gazette](https://www.denvergazette.com/2023/10/10/mysteries-of-colorado-cryptid-creatures-in-the-rockies-84dbbd30-6719-11ee-b078-6f4282a0c19e/), [Denver Public Library](https://history.denverlibrary.org/node/25284)

Map data © OpenStreetMap contributors.
