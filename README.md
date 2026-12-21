# Iron Relay

A 25v25 isometric shooter for desktop browsers. Rust runs the authoritative match server and the WebAssembly client. The game builds its 3D arenas, music and weapon sounds in code, with no asset downloads or third-party services.

![Iron Relay title screen featuring the Union Station clock and sign](docs/union-station.png)

## Arenas

When the lobby is empty, use **Next Arena** on the title screen to preview a map. The first player to deploy sets the arena. Players joining later enter the same match. After each played round the server advances through the six arenas in this order.

**16th St Mall** opens the rotation. Teams approach from the upper left and lower right along the shuttle lanes. Use the kiosks, parked buses and cross street to flank.

**Union Station** is a stylized version of downtown Denver facing the historic station across a pedestrian plaza. Take cover behind the kiosks, fly onto a planter or cross Wynkoop Street between the parked cars.

**Coors Field** takes place outside the home plate gates. Play the open baseball diamond or use the ticket counters and parked cars along the street.

**Red Rocks** brings the action to the amphitheatre near Morrison. Fly onto the stage, take cover behind speaker stacks, or cross the rows of benches between the sandstone formations.

**Wash Park** has long sight lines across the Big Field. Volleyball nets mark the courts and do not block movement or shots. Picnic tables, shade tents and trees provide cover around the edges.

**Meow Wolf** takes place at Convergence Station in Denver. Flank around the stepped exterior or fight between the highway supports. The elevated roads and moving cars, buses and trucks fade near your player. Traffic is scenery.

## Launch

Use stable Rust with the wasm32-unknown-unknown target and wasm-bindgen-cli 0.2.114 (matching Cargo.lock). Use a desktop browser with WebGL 2, keyboard and mouse.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
./run.sh
```

Skip the first two commands if the tools are installed. Open http://127.0.0.1:8090/ in one or more tabs. Each deployed tab is a player. Deploying remembers your callsign in this browser for the same server address. The menu shows a live spectator view. The first human deployment resets the demo and starts the real round. Close a tab to disconnect. Ctrl+C stops the server.

For trusted LAN play, stop the previous instance, then run:

```sh
RELAY_ADDR=0.0.0.0:8090 ./run.sh
```

Other players use http://<host-LAN-IP>:8090/ on the same network. Default binding is loopback only. The prototype uses guest names and plain HTTP locally. It does not provide accounts, TLS termination, matchmaking, persistence or public-server abuse protections. The browser chooses wss on an HTTPS host.

## Match rules

Use **Switch mode** before anyone deploys. The first deployment chooses both the arena and the mode for the lobby.

### King of the Hill

Solo survival on five times the ground area of Deathmatch. Press Space during the ten-second flyover to jump, or wait for automatic release. Steer with WASD. The parachute opens automatically. Combat and jetpack controls resume on landing. Late joiners take over a surviving bot or spectate until the next round.

Every minute, the safe rectangle loses ten percentage points of its original area. The final minute uses the central ten percent. The green line on the radar and ground marks the boundary. Red terrain costs 10 HP per second. A medkit can still save you while downed. After elimination, use **←** and **→** to follow the previous or next survivor. The camera automatically follows another survivor if your target dies or leaves.

The last survivor wins. At ten minutes, surviving players rank by kills, then remaining health plus armor. Identical results draw. Eliminated players rank by survival time, then kills. Hold Tab to see individual standings and deaths.

### Team Deathmatch

One five-minute round, 25 per team, followed by a 60-second results break and automatic restart. Incoming humans join the smaller human roster, replacing bots first. By default bots maintain at least six combatants per side and can fill an odd slot. Set RELAY_BOTS=0 for a human-only match or RELAY_BOTS=25 for full teams. Bots score normally. Humans are never switched during a match.

Kills decide the winner. If tied, more revives wins. Equal kills and revives means a draw. Team points are shown separately (100 per kill, 25 per revive). Friendly fire and self-damage are off. Downing alone does not score a kill.

### Controls and equipment

- WASD moves relative to the screen. Scroll the mouse wheel to zoom in up to 2.3× or back out to the standard view. Hold Shift while moving for 1.55× speed for up to five seconds. Endurance recovers over ten seconds after a one-second delay. At exhaustion you need a third of the bar to sprint again. Aim with the mouse and hold left click to attack. Aim bullets at the torso and explosives at the ground.
- 1 machine gun, 2 shotgun, 3 rocket launcher, 4 grenade, 5 air raid. Shotgun pellets deal up to 80 damage each with exponential falloff. Lethal shotgun hits within three units trigger directional breakup. Each round starts with one loaded magazine and one spare per gun, including one grenade refill. Empty weapons reload automatically when a spare is available. Switching guns cancels the reload without consuming a spare. Weapon-specific ammo boxes add one matching spare even with a full magazine and respawn after 18 seconds. Gold radar squares show supplies for the selected weapon even when fully loaded. Weapon icons above slots 1–4 show available packs including the starting spare. Each completed reload spends one pack. Air raids require a supply pickup.
- Walk over supplies to stash them. Loaded rounds, spare packs, air raids and unused supplies survive respawns and reset each round. Q restores armor, H uses a medkit (even while downed), F activates overdrive and T activates rapid fire. Each boost adds ten seconds. Rapid fire bypasses cooldowns and reload delays for every weapon. Hold fire to spend one round per server tick, including grenades and stored air raids. Air raids stack and use slot 5. The radar shows allies, nearby opponents and available air-raid pickups.
- The outer part of the circular bullet hitbox approximates limbs. Such a hit leaving 23 HP or less grants 35 downed HP and up to 60 seconds to crawl. You can shoot, switch weapons and reload while crawling. Further damage can finish a downed player. Crawl onto a green medkit to self-revive with 100 HP and no rescue points. Blue bars above players show armor and red bars show health. Any teammate may hold E within 2.7 units, with a clear path for two seconds, to restore 60 HP. Bleed-out credits the attacker. In Deathmatch, death triggers a directional fall, directional spatter that darkens over the round and a two-second respawn.
- Hold Space to fly, release to descend. Each player gets 120 seconds of flight per round, shared across lives. Hovering burns fuel. Release Space over a container or crate to land on its roof without spending fuel. Walk off an edge to drop back down. Point at an enemy to aim at their elevation. Cover still blocks shots. Land for supplies, sprinting and rescues.
- Air raids strike after 0.8 seconds. Five bombs enter at 32 m/s and accelerate under Earth gravity, sharing one blast. They hit a 12-unit radius for up to 260 damage. Rockets, grenades and raids shake the screen. Firing a shotgun adds light recoil. Launching a rocket pushes you back two map units over a third of a second. Walls stop the push, but roof edges do not. Machine guns, shotguns and launchers emit muzzle smoke. Air raids leave a broad cloud for seven seconds. Rocket and grenade smoke trails fade over five seconds after impact. V toggles shake. Machine-gun brass and shotgun hulls bounce and remain for 30 seconds after settling.
- Hold Tab for kills, deaths, standings and track details. A new beat is randomly selected each round. B toggles music and M toggles all audio. Escape opens the field manual without stopping multiplayer.

## Effects

Gunshots leave directional marks, while explosive eliminations scatter stylized limbs with individual drip trails. Walking through fresh blood leaves alternating boot prints. Marks darken as they dry and lose 32% of their opacity between minutes two and three, remaining visible until the round ends. Late arrivals receive the round’s existing marks. The next round starts with clean surfaces.

## Code

- sim — shared arena collision geometry, constants, wire types, scoring and win rules.
- server — Axum WebSockets at /ws. One authoritative 30 Hz simulation. The server accepts input intent, resolves movement, hits, pickups, timers, bots and scores, and broadcasts JSON snapshots at 15 Hz during play. Slow clients skip obsolete snapshots.
- client — Rust compiled to WebAssembly. WebGL 2 static and dynamic vertex batches, isometric camera, interpolation, DOM HUD and Web Audio. HTML/CSS supply the page shell and styling. The only JS is WebAssembly loading and generated bindings.
- web/pkg — generated by run.sh, ignored by Git.

Run `cargo test --workspace` to test mechanics and generated audio. Run `cargo fmt --check` for formatting. After changing client or shared Rust code, rebuild the client with run.sh and reload the browser.

This is an initial playable build. It uses geometric characters, approximated limb hits and lightweight bots, with no client-side movement prediction or latency compensation. Local socket load tests do not measure rendering on 50 separate devices or internet performance.

## Editing 3D assets

The Sculta scenes in `client/assets` define the operators, weapons, supplies and trees. Edit the `.pipe` sources and run `SCULTA=/path/to/sculta client/assets/bake.sh` from the repository root. Commit the exported OBJ files with the scenes so normal builds work without Sculta.

Use Z up and +X forward. Name each part `GROUP_Palette_Part` using the colors in `client/build.rs`. The Team material takes its color from the operator or pickup. Keep faces convex for fan triangulation. Cargo compiles the meshes and normals into the WASM client, so the browser needs no extra model requests.
