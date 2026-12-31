# Denver Rumble

A 25v25 isometric shooter for browsers on computers, tablets and phones. Rust runs the authoritative match server and the WebAssembly client. The game builds its 3D arenas and weapon sounds in code, and its soundtrack is rendered from code too, with no third-party services.

![Denver Rumble title screen featuring the Union Station clock and sign](docs/union-station.png)

## Champions

![El León on the champion screen, screaming, with a chainsaw almost as long as he is tall](docs/champions.jpg)

Six champions, one screen. Drag to turn them, scroll for a closer look, and use the cards or the arrow keys to change. Their eyes follow the pointer. Each has a signature move. El León also starts with the chainsaw in hand.

They are not model files. [client/src/render/heads.clay](client/src/render/heads.clay) and [heroes.clay](client/src/render/heroes.clay) describe each one in lines of text (balls, caps, boxes, rings and mops), and the game sculpts the meshes from it while the title screen shows. The first lines of `heads.clay` explain the syntax.

## Arenas

When the lobby is empty, use **Next Arena** on the title screen to preview a map. The first player to deploy sets the arena. Players joining later enter the same match. After each played round the server advances through the sixteen arenas in the order below.

Every arena is built twice: a small one for Team Deathmatch and a huge one, five times the ground, for King of the Hill.

**16th St Mall** opens the rotation. Teams approach from the upper left and lower right along the shuttle lanes. Use the kiosks, parked buses and cross street to flank. King of the Hill opens up several blocks around the Daniels & Fisher Tower, with Skyline Park, the Paramount Theatre, light rail on the cross streets and alleys behind the shops.

**Cheesman Park** is fought around the white marble pavilion at dusk. Fly onto its terrace to fire over the balustrade, push along the hedges beside the long pool, or flank on the curving park drive. King of the Hill opens up the neighborhood, from the Botanic Gardens conservatory and Capitol Hill mansions to a playground and a Pride stage. The park was once a cemetery, so watch for sunken patches in the grass and a few graves that nobody closed.

**City Park** is a summer Sunday at City Park Jazz, on the shore of Ferril Lake below the pavilion. The lake is shallow enough to cross on foot, so fight around the fountain and the swan boats, or hold the low walls along the boardwalk. King of the Hill adds the nature museum, a golf hole, a market and the rose garden. The geese do not take sides.

**Denver Zoo** is a bright late morning among toy-sized exhibits, with a turning carousel in the middle and a little train circling the grounds. Fight around the entrance gate, snack stalls, rocks, penguin pools and hollow logs. King of the Hill opens up the whole zoo, from Elephant Passage and Bear Mountain to the flamingos and sea lions.

**Confluence Park** is a clear summer afternoon where Cherry Creek meets the South Platte, below the brick REI powerhouse. Fight through shallow water, kayak chutes, footbridges and sandy banks, using boulders, parapets and kayak racks as cover. King of the Hill adds the aquarium, Elitch Gardens, the trolley yard, Highland houses and a skate park.

**Tennyson Street** is First Friday in Denver's Berkeley neighborhood, with the Oriental Theater's marquee lit and bulbs strung over the road. Fight between food trucks, art tents, parked wagons and an old yellow streetcar. A cat cafe, an outdoor gear shop and a barbecue pit look out over the fight. King of the Hill opens up the blocks around it, with a park, a community garden, bungalow yards and a brewery.

**Larimer Street** is Denver's first historic district on a warm, slightly wet night, with festoon lights and Colorado flags strung over the brick. Fight around the street clock, the horse-drawn carriage, glass dining rooms and flower stands. King of the Hill adds a market, a fountain court, Skyline Park's clock tower and the plaza below the Cash Register building.

**Art Museum** is set on the plaza below the Denver Art Museum's titanium prow on a bright winter morning. Fight through the giant picture frame in the middle, or flank past the broom and dustpan, the Angus cattle and the art crates. King of the Hill adds the library, the Ponti towers with their bridge, and the Clyfford Still and Kirkland museums.

**Casa Bonita** puts the fight outside the pink restaurant on West Colfax in Lakewood at sunset, under its bell tower and gold dome. The cliff divers' waterfall, Black Bart's cave, the mariachi band and the sopapillas have all moved outdoors around the fountain and parking lot. King of the Hill adds a market, a mural yard, a motel, a diner and light-rail tracks.

**Colfax Avenue** is East Colfax late at night, and twice as long as any other arena, as the longest avenue in America should be. From west to east: the 1UP Arcade Bar, the Fillmore Auditorium, the Ogden Theatre, Voodoo Doughnut, the Bluebird, Pete's Kitchen, Denver Biscuit Company and Lost Lake Lounge, with a 7-Eleven across the street. The Bluebird's neon marquee hangs over wet asphalt, next to a motel sign missing a letter and a taped-off chalk outline of someone and their scooter. Rapid transit now runs down the middle: red bus lanes, stations under white arches, and two long 15L buses stuck behind each other. The parking is gone and the one lane left for cars has not moved in a while. Fight around the buses, police cruisers, dumpsters and kerbside sofas. King of the Hill rearranges them around a motel court with a drained pool, back alleys, flats and bungalows.

**Denver Airport** is a stormy golden dusk on Peña Boulevard, fought around the rearing Blue Mustang and its glowing red eyes. The road splits around the horse's grassy mound, with solar panels, shuttle buses, guard rails and spilled luggage for cover and the terminal's white tents behind. King of the Hill follows the highway to its end at the terminal, with a solar farm, rail station and hotel to the west and a jet apron, garage and rental lot to the east. Look out for the gargoyle in the suitcase.

**Union Station** is a stylized version of downtown Denver facing the historic station across a pedestrian plaza. Take cover behind the kiosks, fly onto a planter or cross Wynkoop Street between the parked cars. King of the Hill opens up the whole station district, with trains under the white canopy behind the hall, the bridge landing and light rail to the west, the bus concourse and 17th Street gardens to the east, and LoDo's brick warehouses and rooftop bars across the street.

**Coors Field** takes place outside the home plate gates. Play the open baseball diamond or use the ticket counters and parked cars along the street. King of the Hill moves inside the ballpark, from the diamond, dugouts and purple mile-high seats to the bullpens, the rock garden, McGregor Square and the bars on Blake Street.

**Red Rocks** brings the action to the amphitheatre near Morrison. Fly onto the stage, take cover behind speaker stacks, or cross the rows of benches between the sandstone formations. King of the Hill opens up the whole park: Ship Rock and Creation Rock tower over the rows, with tour trucks backstage, the Trading Post, a tailgate car park, the tracks of Dinosaur Ridge and trails where mule deer graze.

**Wash Park** has long sight lines across the Big Field. Volleyball nets mark the courts and do not block movement or shots. Picnic tables, shade tents and trees provide cover around the edges. King of the Hill opens up the whole park, from the white boathouse and pedal boats on Smith Lake to the tennis courts, bowling greens, flower gardens and the bungalows along Downing Street.

**Meow Wolf** takes place at Convergence Station in Denver. Flank around the stepped exterior or fight between the highway supports. The elevated roads and moving cars, buses and trucks fade near your player. Traffic is scenery. In King of the Hill, four alien worlds spill into the streets around the building: an ice cathedral, a neon alley city, a glowing mushroom lagoon and a cosmic junkyard.

## Launch

Use stable Rust with the wasm32-unknown-unknown target and wasm-bindgen-cli 0.2.114 (matching Cargo.lock). Play in any browser with WebGL 2, with a keyboard and mouse or with two thumbs.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
./run.sh
```

Skip the first two commands if the tools are installed. Open http://127.0.0.1:8090/ in one or more tabs. Each deployed tab is a player. Deploying remembers your callsign in this browser. The menu shows a live spectator view. The first human deployment resets the demo and starts the real round. To leave a match, open the menu (Escape, or ☰ on a phone) and choose **Leave match**, or close the tab. Ctrl+C stops the server.

Phones and computers on the same Wi-Fi can join. The server prints the address to open on them when it starts, such as http://192.168.1.20:8090/. Type the `http://` too, because some phones try `https://` first. To keep the game on this computer only, run:

```sh
RUMBLE_ADDR=127.0.0.1:8090 ./run.sh
```

The prototype uses guest names and plain HTTP locally. It does not provide accounts, TLS termination, matchmaking or persistence. The browser chooses wss on an HTTPS host.

### Hosting

The server limits what one visitor can use. Each open page is one connection, including title screens.

| Variable | Default | Meaning |
|---|---|---|
| `RUMBLE_ADDR` | `0.0.0.0:8090` | Address and port to listen on |
| `RUMBLE_MAX_CONNECTIONS` | 400 | Open connections in total |
| `RUMBLE_PER_IP` | 64 | Open connections from one address. A home or office usually shares one. An IPv6 /64 counts as one |
| `RUMBLE_ORIGINS` | none | Other sites whose pages may connect, separated by commas, such as `https://play.example.com`. The server's own address always works |

A connection may send a burst of 240 messages, then 120 a second. Messages beyond that are dropped, and the connection is closed if it stays over the limit for five seconds. The game sends about 34.

To let people outside your network play without opening a port, run the game for this computer only and put a [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/) in front:

```sh
RUMBLE_ADDR=127.0.0.1:8090 ./run.sh
cloudflared tunnel --url http://127.0.0.1:8090   # in a second terminal, prints a temporary https address
```

Visitors are then counted by the address Cloudflare reports. The server believes that report only from a tunnel on the same computer. Behind any other proxy on the same computer all visitors count as one address, so raise `RUMBLE_PER_IP`, and list the public site in `RUMBLE_ORIGINS` if the proxy changes the Host header.

## Match rules

Pick the kind of game on the title screen: the co-op campaign, **Team Deathmatch** or **King of the Hill**. Then pick a champion and a callsign. The first player to deploy chooses both the arena and the mode for the lobby. While a match runs, the title screen hides the other of Team Deathmatch and King of the Hill. Co-op stays available.

### King of the Hill

Solo survival on five times the ground area of Deathmatch. Press Space during the ten-second flyover to jump, or wait for automatic release. Steer with WASD. The parachute opens automatically. Combat and jetpack controls resume on landing. Late joiners take over a surviving bot or spectate until the next round.

Every minute, the safe rectangle loses ten percentage points of its original area. The final minute uses the central ten percent. The green line on the radar and ground marks the boundary. Red terrain costs 10 HP per second. A kill or any supply can still save you while downed. After elimination, use **←** and **→** to follow the previous or next survivor. The camera automatically follows another survivor if your target dies or leaves.

Whoever falls leaves a bag with the armor, medkits, spare packs, started magazines and air raids they carried, and at least one machine-gun pack. Walk over it to loot it. White diamonds mark bags on the radar. A bot with no ammo walks to a supply, including a bag.

The last survivor wins. Bots spread out around their landing spots. For the first 90 seconds, and while ten or more are still alive, they ignore anyone farther than 15 units. After that they hunt whoever is nearest. Once no person is left alive, the round ends within ten seconds. Otherwise at ten minutes, surviving players rank by kills, then remaining health plus armor. Identical results draw. Eliminated players rank by survival time, then kills. Hold Tab to see individual standings and deaths.

### Team Deathmatch

**Co-op campaign.** One to eight players take Denver back, one stage at a time. Choose **Co-op campaign** on the title screen, start one and share the word it shows, or the link that ends in it. Friends can join before or during a stage, by code, by link or from the list of open campaigns. The server runs every match, so the campaign goes on if the host leaves. A hit that takes you to 0 puts you down for 15 seconds with 35 HP, wherever it landed. Enemies who see nobody standing nearby come to finish you, but slowly enough for a friend to reach you. A friend within 2.7 units, with a clear path, gets you up in two seconds, and so does a kill or any supply. If those 15 seconds run out, you come back two seconds later where you fell, with your weapons, spare packs, medkits and air raids, and five seconds of invincibility. Armor returns to 30. While you are down or dead you can pick another champion to come back as. There are no lives to lose: the wave, the objective and the boss carry on as they were, even if the whole squad falls. If the connection drops, keep the tab open. It automatically rejoins the same campaign with your callsign and champion if there is room. Return within three minutes on the same stage to keep your position, kills and supplies. The server remembers the last 32 disconnected players per campaign. An empty campaign closes after three minutes. There are 17 stages, from Red Rocks to a secret base under Denver International Airport, each with three waves, an objective and its own boss. The 16th Street Mall goes on inside the Capitol, where a horde of zombies guards the mayor. Every boss is weak to one weapon, shown under its name, which does double damage with a burst, a shout and a sound of its own. Bosses' shockwaves break against cover, so hide behind something or fly over them. Before every stage a map of Denver shows how much you have taken back and moves your marker to the next stop. During an objective, gold stars on the radar and gold arrows at the edges of the screen show the way and the distance to everything you still have to find. Red arrows do the same for the last enemies of a wave, elites and bosses. Hold **G** or the radar for a large map. Drag the map of Denver to look around, and zoom with the wheel, a pinch, the buttons or + and −. The host can skip to any stage by picking it on the map, or with the arrows. Each stage you win adds to your score: 10 points for every second under ten minutes, 20 for every kill in those ten minutes, and 1,000 for not dying, less 250 per death. Time on the map is free. A stage counts once, and only if you were there for at least half of it. After the last stage your browser compares the campaign with your last one and your best one, and the title screen shows your best score. [docs/campaign.md](docs/campaign.md) has the route, the bosses and the local legends behind them.

One five-minute round, 25 per team, followed by a 30-second results break and automatic restart. Incoming humans join the smaller human roster, replacing bots first. By default bots maintain at least six combatants per side and can fill an odd slot. Set RUMBLE_BOTS=0 for a human-only match or RUMBLE_BOTS=25 for full teams. Bots score normally. Humans are never switched during a match.

Kills decide the winner. If tied, more revives wins. Equal kills and revives means a draw. The board shows kills, deaths and revives, not a points total. Friendly fire and self-damage are off. Downing alone does not score a kill.

### Signature moves

Press **Q** or tap the move beside **FLY** when it glows. The meter starts half full and takes 60 seconds to fill from empty. Each kill saves 8 seconds. Signature moves kill through walls and armor at any height. Invincible players are safe.

| Champion | Move | What it does |
| --- | --- | --- |
| Rocket Baron | Rapid Unscheduled Disassembly | Calls down a giant steel rocket. |
| Glad Sad | Brain Parasites | Sends ten brains with teeth hunting for heads. Each eats two. The deadliest of the six. |
| Joe Brogan | Three-Hour Kettlebell | Swings a giant kettlebell around him. |
| Ben Sharpiro | Facts Don't Care | Fires a stream of high-speed facts. |
| Jordan Lobsterson | Lobster Hierarchy | Sends eight giant lobsters charging in every direction. Each bends toward the nearest enemy ahead of it and grabs the first one it reaches. |
| El León | ¡Afuera! | Throws a giant chainsaw that cuts on the way back, too. |

### Touch controls

- Left thumb moves. Push all the way to sprint.
- Right thumb aims and shoots. Drag to aim, with help from the game to settle on an enemy near the line. Tap or hold without dragging to shoot the nearest enemy in the open.
- Rockets, grenades and air raids fire on release, and the drag sets how far a grenade or air raid goes. Slide back to the middle to cancel.
- Tap the glowing button beside FLY to use your signature move.
- Tap FLY to take off and LAND to come down. Tap a weapon to pick it, and the score for the standings.
- The camera zooms by itself. To change it, tap + and − on the screen, or pinch with two fingers on one side of the screen. ☰ opens the menu, with switches for music, sound and shake.
- The game works upright and sideways. Where the browser allows it, deploying fills the screen and turns it sideways. On an iPhone, add the page to the Home Screen to hide the address bar.

### Controls and equipment

- WASD moves relative to the screen. Scroll the mouse wheel to change weapons; it skips empty ones. After the last stage the newspapers tell what became of Denver; Enter skips to the score. The camera zooms by itself: it moves in for a duel, and backs off when enemies are far away or someone comes up behind you. To zoom yourself, hold Shift and turn the mouse wheel. Hold Shift while moving for 1.55× speed for up to seven and a half seconds. Endurance recovers over ten seconds after a one-second delay. At exhaustion you need a third of the bar to sprint again. Aim with the mouse and hold left click to attack. Aim bullets at the torso and explosives at the ground.
- 1 machine gun, 2 shotgun, 3 rocket launcher, 4 grenade, 5 chainsaw, 6 flamethrower, 7 air raid. Hits in the back do 50% more damage, except from campaign enemies to players. Shotgun pellets deal up to 80 damage each with exponential falloff. Lethal shotgun hits within three units trigger directional breakup. Each round starts with one loaded magazine and one spare per gun, including one grenade refill. Empty weapons reload automatically when a spare is available. When a weapon has no rounds or spares left, you switch to the first weapon that does, with the chainsaw as the last resort. Switching guns cancels the reload without consuming a spare. Weapon-specific ammo boxes add one matching spare, or three rockets, even with a full magazine and respawn after 18 seconds. Pale diamonds on the map show supplies for the selected weapon even when fully loaded. The number on a gun is the rounds left, loaded and in spare packs. The flamethrower shows the percent of fuel left, counting spare tanks. An air raid shows how many you hold, and the chainsaw shows ∞. Each completed reload spends one pack. Air raids require a supply pickup.
- Kills without dying build a streak, counted under the score. An announcer calls out every kill from the second on. In the campaign it calls every fifth. Five is "¡Vergatario!". Two kills within four seconds, or two at once, earn a joke instead, at most once every ten seconds, or every thirty seconds in the campaign. Two kills within a second and a half make your champion speak up instead, and you hear nearby champions do the same. El León has something to say about single kills too, in Spanish, and shouts his own signature move. Bosses greet you, taunt you and have last words, with captions. Those lines are in `client/assets/characters.txt`; `characters.py` records them with synthetic voices that are described in words, never cloned. Anyone who burns to death on your screen, you included, gets a "BUUUUURN!". The campaign waits three times as long before it will say that again. About two in three of your own deaths echo with a long "FAAAAAAAAH!" instead of a joke. Every fifth kill drops a gold star near the victim that only you can see and collect, marked in gold on the radar. In the campaign a star comes every fifteenth kill. Grab it within 30 seconds to turn to gold and take no damage, from players or the zone, for 30 seconds. You can still attack. The gold blinks for the last three seconds. Bots build streaks but never earn stars.
- You can take every supply you touch, however many you have. Medkits pile up, and one heals you to 100 HP by itself whenever your health drops below 50, or gets you up if you are downed. A blow that kills outright leaves no time for one. Armor adds 100 with no limit. It works as a second layer of health: bullets, explosions and fire use it up before they touch your health. Signature moves, the chainsaw and the zone in King of the Hill ignore it. Overdrive and rapid fire last ten more seconds each. Loaded rounds, spare packs, medkits and air raids survive respawns and reset each round. Rapid fire bypasses cooldowns and reload delays for every weapon. Hold fire to spend one round per server tick, including grenades and stored air raids. Air raids stack and use slot 7. The map shows your position and heading, the area on screen, allies, nearby opponents and available air-raid pickups.
- Outside the campaign, the outer part of the circular bullet hitbox approximates limbs. Such a hit leaving 23 HP or less grants 35 downed HP and up to 15 seconds to crawl. You can shoot, switch weapons and reload while crawling. Further damage can finish a downed player. You get back up by killing an enemy, or by crawling onto any supply (60 HP, or 100 HP from a green medkit). None of this scores rescue points. Your side is always blue and the enemy always orange, whichever team you are on: outlines, health bars, capes, shots, score and kill feed. You have a white outline and a green ring. Friends also carry an arrowhead and are round on the radar, enemies are pointed, and the crosshair turns red over an enemy, so nobody has to rely on color. Armor is a thin white line over the health bar. Point at a player to see their name. Friends who are people always show theirs. A teammate who stays within 2.7 units, with a clear path for two seconds, restores 60 HP and can keep shooting. Bleed-out credits the attacker. In Deathmatch, death triggers a directional fall, directional spatter and a two-second respawn. You come back invincible for five seconds, in gold, and shooting does not end it. A gold countdown over your head and above the weapon bar shows the time left and turns red for the last two seconds. So camping at a spawn area earns nothing.
- Hold Space to fly, release to descend. Each player gets 120 seconds of flight per round, shared across lives. Hovering burns fuel. Release Space over a container or crate to land on its roof without spending fuel. Walk off an edge to drop back down. Point at an enemy to aim at their elevation. Cover still blocks shots. Supplies are only on the ground. Sprint and rescues work once you are standing, including on a roof.
- Air raids strike after 0.8 seconds. Five bombs enter at 32 m/s and accelerate under Earth gravity, sharing one blast. They hit a 12-unit radius for up to 260 damage. Rockets, grenades and raids shake the screen. Firing a shotgun adds light recoil. Launching a rocket pushes you back two map units over a third of a second. Walls stop the push, but roof edges do not. Machine guns, shotguns and launchers emit muzzle smoke. Fresh bullet holes and chainsaw cuts glow orange, flames char the surface, and explosions leave cracked soot on the ground and nearby walls. Each browser keeps recent marks from the shots it sees until the cover falls or the round ends. Air raids leave a broad cloud for seven seconds. Rocket and grenade smoke trails fade over five seconds after impact. V toggles shake. Machine-gun brass and shotgun hulls bounce and remain for 30 seconds after settling.
- Explosives take the scenery apart. A rocket, grenade or air raid next to a car, bench, planter or kiosk blows it up. Buses, food trucks and huts take an air raid or two hits, small houses two or three, and they smoke in between. Rubble gives no cover, and whoever stood on the roof falls. Landmarks, big buildings, cliffs and whatever holds up a bridge or a canopy always stand. Everything is back for the next round.
- Hold Tab for kills, deaths, standings and track details. The next round plays another track, chosen at random. Casa Bonita has its own: mariachi techno. B toggles music and M toggles all audio. Escape opens the field manual without stopping multiplayer.

## Effects

Pick one of six champions before you join: Rocket Baron, Glad Sad, Joe Brogan, Ben Sharpiro, Jordan Lobsterson or El León. Your champion determines your signature move. El León also starts with a chainsaw in hand. Capes, shoulder rims and jet packs show the team color. Bots wear them too.

The flamethrower reaches 8.5 units. A touch deals 7 damage, then whoever it hit burns for four more seconds and loses 36 HP. Armor burns away before health does. A tank lasts eight seconds of fire, shown on the fuel gauge, which blinks when a quarter is left. When it is empty you switch weapons. You start with one tank, and each fuel can adds another. The chainsaw needs no ammo and reaches 3.4 units. It kills at once whatever the armor, in one of four ways, and the cut takes a moment. Bosses, their lieutenants and objectives lose 22 HP per bite instead. Neither gets through walls, spawn protection or invincibility.

A character flashes red when hit. The blood mist depends on the weapon: a narrow jet for bullets, a fan for shotgun pellets, a burst for rockets, a rising column for grenades and a wide cloud for air raids.

Gunshots leave directional marks, while explosive eliminations scatter stylized limbs with individual drip trails. Walking through fresh blood leaves alternating boot prints. Marks darken as they dry, start to fade after 68 seconds and disappear after 90. Late arrivals receive the marks still visible. The next round starts with clean surfaces.

## Code

- sim — shared arena collision geometry (`arenas/` holds the layouts, one small and one huge file per arena except for the first six small ones, which live in `lib.rs`), constants, wire types, scoring and win rules. Huge scenery, and the small scenery of the later arenas, is in `client/src/render/arenas/`. The first six small maps are drawn in `client/src/render` (`denver.rs`, `coors.rs`, `red_rocks.rs`, `wash_park.rs`, `wolf.rs` and `mall.rs`).
- server — Axum WebSockets at /ws. One authoritative 30 Hz simulation. The server accepts input intent, resolves movement, hits, pickups, timers, bots and scores, and broadcasts JSON snapshots at 15 Hz during play. Slow clients skip obsolete snapshots.
- client — Rust compiled to WebAssembly. WebGL 2 renderer with a dark, gothic look, isometric camera, interpolation, DOM HUD and Web Audio. `render/gpu.rs` runs the frame: sun shadow map, the scene upside down for puddles and lakes (`#define MIRROR`), physically based lighting with up to 24 point lights, six of which throw shadows (`render/lamps.rs`), into a multisampled HDR target, ambient occlusion, surface damage, mist with shafts of light, soft particles, tilt-shift lens blur, bloom, motion blur and a filmic grade. `sky.frag` paints an HDR sky for every arena and `filter.frag` blurs it for each roughness, so everything is lit by its surroundings. `render/bounce.rs` traces how light bounces between walls and streets when an arena loads, spread over a second or two, and how much sky each place sees. Shadows soften with distance, and skin and leaves let light through. Shaders live in `render/shaders`, time of day and lights per arena in `render/light.rs`. Fighters stand two units tall, like the people and cars around them. They are jointed models that move at the full frame rate: `render/gait.rs` remembers each body between frames, so feet stay where they were put down and poses blend, `render/joint.rs` bends elbows and knees in the shader, `render/cloth.rs` swings the capes and `render/ragdoll.rs` lets the dead fall by physics. `matter.frag` paints ten seamless materials (concrete, asphalt, rock, brick, grass, wood, cloth, leather, metal and earth) into textures when the game starts, and `scene.frag` lays them over everything with relief, small shadows and wear. `render/scars.rs` projects up to 256 marks onto the visible surfaces in one instanced draw. Smoke rolls upward in the wind and picks up light from nearby fires. `render/heat.rs` reuses the half-resolution occlusion buffer to bend the view above up to 48 flames. On wet streets, lamp-lit rain splashes on cars and roofs and sends rings across puddles. Snow falls in the light of the Tennyson marquee and across the Art Museum’s winter plaza. `render/weather.rs` caches a view straight down from the sky and redraws it after destruction so flakes settle only on exposed scenery. A single instanced draw uses the match clock and fixed seeds for up to 2,304 rain effects or 1,536 flakes. The two cheaper settings draw two thirds and one third as many. The fighter mask keeps silhouettes clear. A slow machine first loses heat shimmer, detailed smoke lighting, mirrored scenes, lamp shadows and sun shadows that soften with distance. Phones start at this setting, with room for 64 marks. The renderer then lowers resolution and finally drops anti-aliasing, occlusion, mist and blur, retaining 24 marks with simpler shading. `music.rs` streams the song of the round from `web/music` and loops it without a gap. HTML/CSS supply the page shell and styling. The only JS is WebAssembly loading and generated bindings.
- tunes — the soundtrack as code. FM, analog, piano, organ and drum machine voices play written parts through a mixing desk with sidechain, reverb, tape echo and mastering. `cargo run --release -p rumble-tunes -- web/music` renders all ten songs, or only the ones whose numbers follow. It needs macOS and ffmpeg for the AAC files. `TUNES_PARTS=DIR` also saves every instrument on its own.
- web/pkg — generated by run.sh, ignored by Git.

Run `cargo test --workspace` to test mechanics and generated audio. Run `cargo fmt --check` for formatting. After changing client or shared Rust code, rebuild the client with run.sh and reload the browser.

This is an initial playable build. It uses approximated limb hits and lightweight bots, with no client-side movement prediction or latency compensation. Local socket load tests do not measure rendering on 50 separate devices or internet performance.

## Editing 3D assets

The Sculta scenes in `client/assets` define the operators, weapons, supplies and trees. Edit the `.pipe` sources and run `SCULTA=/path/to/sculta client/assets/bake.sh` from the repository root. Commit the exported OBJ files with the scenes so normal builds work without Sculta.

Use Z up and +X forward. Name each part `GROUP_Palette_Part` using the colors in `client/build.rs`. The Team material takes its color from the operator or pickup. Keep faces convex for fan triangulation. Cargo compiles the meshes and normals into the WASM client, so the browser needs no extra model requests.
