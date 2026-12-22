# On Table

A top-down toy-car racer in the spirit of Micro Machines. Native program for Linux, Windows and macOS, written in Rust.

    cargo run --release

The finished program is `target/release/on-table`. It is a single file with everything inside, so you can copy it anywhere.

## Ready-made programs
GitHub builds the game for Linux, Windows and macOS on every push (`.github/workflows/build.yml`); the packages are attached to
the run under Actions. Pushing a tag such as `v1.0` also publishes them as a release.

The programs are not signed. macOS refuses to start such a download until you run `xattr -d com.apple.quarantine on-table`
once; Windows asks before the first start.

| Key | Action |
|---|---|
| Arrows or WASD | Drive |
| Space or Shift | Hop over cutlery |
| E or Ctrl | Use the bonus you picked up |
| 2 (in the menu) | Two players at one keyboard |
| C (in the menu) | Time trial |
| X (in the menu) | Mirror mode, once unlocked |
| N (in the menu) | Change your name |
| L (in the menu) | Number of laps, 1 to 5 |
| Tab (in the menu) | Choose a map or the championship |
| T (in the menu) | English or Polish |
| G (in the menu) | Network game |
| R | Put the car back on the track |
| P or Esc | Pause |
| M | Music on or off |
| F or F11 | Fullscreen |

## Tips
- Keep your speed up for the jump between the tables. A slow car falls short.
- Milk, coffee and ink are slippery. Jam, honey and glue are slow.
- Water and foam are slippery, toothpaste is slow.
- In the garden, mud is slow and toadstools throw you over the garden hose. Mind the ladybirds.
- In the garage, oil is slippery, grease and paint are slow. Magnets pull cars towards them, saw blades cross the road and the road crosses itself.
- In the bathroom, sponges throw you over toothpaste tubes. Drive straight onto them.
- On the desk and in the bathroom, fans and hair dryers blow cars sideways. Steer into the wind.
- Driving into cutlery costs more than half your speed, so hop just before it.
- The rolling pin and the baguette can be jumped from the book, or passed through the gap beside them.

## Bonuses
Rows of wrapped boxes lie across the road. Driving through one gives you a bonus, shown on the left; you can hold one at a time.

- Turbo: a burst of speed.
- Oil: a slick behind you. Whoever drives into it spins once round.
- Shield: stops the next hit of any kind, for 8 seconds.
- Snail: the nearest car ahead of you crawls at a third of its speed for 4 seconds, with a snail over its roof. If you lead, it goes to the car behind you, so it is never wasted.
- Rocket: flies straight ahead, leans a little towards a car in its way, and spins the first one it meets. Tall things stop it.
- Shock: spins every car close to you.
- Trap: leaves a box that looks like a bonus, but with a purple ribbon instead of a red one. Whoever takes it spins.
- Teleport: puts you a good way further down the road, landing in a safe place. If there is none ahead, you keep it.

A line on the screen says whom you hit and who hit you. The leader gets only oil, a shield, a trap or a turbo.
Computer drivers use them too. Bonuses work in network games; there are none in the time trial.

## Battle
Press B in the menu (V for two players on a split screen). There are no laps: four cars on a small table, three balloons each.
Being spun by anything or falling off the table costs a balloon; the last car with one wins. Boxes give mostly weapons,
and the teleport takes you to a random place. After two minutes only weapons are left in the boxes; after four the car with
the most balloons wins. Enter on the results goes to the next table (a cutting board, then a workbench split in two by a gap).
Battles are played on one computer only.

## Two players
Press 2 in the menu. The window is split: the left half drives with WASD (hop Left Shift, bonus E, back on track Q), the right half
with the arrows (hop Right Shift or the full stop, bonus Right Ctrl or the slash, back on track Backspace). The second player gets
the next plain car. The championship can be played this way too.

## Time trial
Press C in the menu to drive alone against the clock for as long as you like. Your best lap on each map is kept and drives
along as a ghost. Beating the medal time shown on screen earns the map's medal. Laps are kept in
`ghost-<map>.bin` in the game's folder.

## Things to unlock
The menu shows what is still to be earned.

| Prize | How |
|---|---|
| The garden, the living room, the playroom | Win a race on every map before it |
| Chili, the racer: fast but loose | Win on 3 maps at the hard level |
| Wasabi, the truck: shrugs off mud, spills and the tablecloth | Win 3 medals in the time trial |
| Plum: a little better at everything | Win the championship at the hard level |
| Mirror mode: every map with left and right swapped | Win the championship |

## Maps
Tab opens the map selector. The kitchen, desk, bathroom and garage are open from the start. The garden, then the living room and
the playroom each open once you have won a race on every map before them, at any difficulty, alone or over the network; a medal
marks the maps you have won on. Wins are kept in `wins.txt` in the game's folder: `~/.local/share/on-table` on Linux,
`%APPDATA%\on-table` on Windows, `~/Library/Application Support/on-table` on macOS.

## Championship
Choose CHAMPIONSHIP in the map selector. It is one race on every map you have unlocked, with 10, 6, 3 and 1 points for the four places,
and a podium at the end. Of two drivers with equal points, the one who did better in the last race is ahead. The host of a network
game can choose it too; the next race starts once every person has finished, or 30 seconds after the host at the latest.

## Network game
Up to 4 people can race; the computer drives the remaining cars. Everyone needs the same version of the game.

1. One player presses G, then F2, and becomes the host. The host's address is shown on screen.
2. The others press G and pick the game from the list, or type the host's address.
3. The host presses Enter.

The host's computer must accept UDP port 47650. With the ufw firewall: `sudo ufw allow 47650/udp`. A firewall on a guest's
computer can keep the list of games empty; typing the address still works. To play over the internet, the host must also
forward UDP port 47650 on the router and give out their public address, or everyone can use a VPN such as Tailscale.

## Adding a map
Copy `src/tracks/desk.rs` and add it to `MAPS` in `src/tracks/mod.rs`; `locked: true` makes it a prize for winning on all maps before it. A map is a list of points for the road plus the things lying
around it. The tests check every map in the list: that the road stays on the tables, jumps can be made and computer drivers finish.
Raise `VERSION` in `src/net.rs` whenever a map or the driving changes, so that different versions do not race each other.

## Tests
`cargo test` runs whole races without a window, including one over a simulated poor connection, so it takes about two minutes. `ONTABLE_SHOTS=some/folder cargo run --release` saves pictures of a race driven by the computer (`ONTABLE_MAP=1` for the desk, `2` for the bathroom, `3` for the garage, `4` for the garden, `5` for the living room, `6` for the playroom). With `ONTABLE_CUP=1` or `ONTABLE_CUP_ONLINE=1` it plays a whole championship quickly, with `ONTABLE_MODES=1` a split-screen race and a time trial.

## Credits
- Cars: Racing Pack by Kenney (www.kenney.nl), CC0
- Music: chiptunes by Juhani Junkala (juhanijunkala.com), CC0; the list is in `assets/music/CREDITS.txt`
- Lettering: Paytone One, SIL Open Font License
- Sound output: miniaudio by David Reid, public domain or MIT-0
- Everything else, the three cars to unlock included, is drawn and synthesised by the game itself
