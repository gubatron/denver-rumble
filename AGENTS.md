# Denver Rumble releases

Increment the patch number in the root Cargo.toml once per game update unless the user specifies another version. The client, server and shared simulation inherit that version. Refresh Cargo.lock, rebuild the WebAssembly client and check the title screen before shipping. Use port 8090 for the game.
