# On Table: design and plan

**Intent:** a fun, nostalgic top-down toy-car racer in the spirit of Micro Machines (NES). Driving feel and
track variety come before realism and menus. Delivered as one native Linux executable.

## Approaches considered
| Approach | Outcome |
|---|---|
| 3D (Three.js) | Dropped: the user preferred 2D |
| 2D in the browser (Phaser) | Dropped: the user wants a native binary |
| C++ with raylib | Dropped: the user asked for Go or Rust |
| Go with Ebitengine | Needs X11 development headers to build, which are not installed |
| **Rust with macroquad** | **Chosen:** builds with what is installed. Sound goes through a bundled copy of miniaudio, because macroquad's own audio needs ALSA headers |

## What it does
- Solo: 1 player and 3 computer cars, 3 laps, countdown, positions, lap times, minimap, results.
- Kitchen map: two tables with a gap. One crossing is a ramp jump, the other a narrow ruler bridge.
- Ramps, a hop button for cutlery, milk (slippery), jam and honey (slow), chilli boost pads, a rolling orange,
  and table edges to fall off, with a respawn.
- Computer drivers: racing line, hops, overtaking, occasional mistakes, mild rubber-banding, 3 difficulty levels.

## Structure
- `src/sim/`: rules, physics and computer drivers. No drawing or sound, fixed 120 Hz step, testable without a window.
- `src/tracks/`: one file per map, data only. `src/gfx/`: drawing. `src/audio.rs`: synthesised sound and music.
- Assets are compiled into the executable.

## Checks
- Headless tests: full race completes, no car gets stuck, gap jump works at speed and fails when slow, hop clears cutlery,
  edge fall respawns, shortcuts do not count, all respawn points are safe.
- Screenshots of the running game are inspected.

## Left out
Gamepads, other maps, Windows and macOS builds.

## Added later
- Player name, 1 to 5 laps, English and Polish, a map twice as long (four tables).
- A second map, the desk, with fans, marbles and its own scenery. All maps are listed in `src/tracks/mod.rs`.
- A third map, the bathroom, with sponges that throw cars over tubes, hair dryers and ducks.
- A fourth map, the garage, with magnets, saw blades and a crossing.
- A championship over all maps (`src/cup.rs`), alone or over the network. The host counts the points and sends them out.
- A fifth map, the garden, locked until a race has been won on every earlier map (`tracks::open`), and a map selector with a small picture of each map.
- Two more locked maps, the living room and the playroom. Their roads were drawn by hand; the scenery beside them was placed by a script into the free space.
- Programs for Linux, Windows and macOS are built by `.github/workflows/build.yml`; the game keeps its files in the usual folder of each system (`profile::default_path`).
- Bonuses: boxes placed by `Track::place_crates` give a turbo, an oil slick, a shield or a snail (`sim::Item`). Each computer decides for the cars it looks after; `CarState` carries a use counter, the item and its target, so nothing extra is sent.
- Split screen for two (`Race::second`, two cameras in `View`, `hud::Pane`), a time trial with a recorded ghost (`ghost.rs`, `Race::alone`), and prizes kept as notes in `progress.rs`: three cars with their own handling (`sim::Tune`, chosen by paint number) and a mirror mode that only flips the picture and the steering.
- More bonuses and battles: `Item` also has a rocket (`Race::shots`), a shock, a trap (a `Slick` with `fake`) and a teleport (`Car::warp`); the snail was made stronger (`SNAIL_TIME`, `SNAIL_PACE`) and always finds a target; `Race::strikes` records who hit whom for the screen. `Race::battle` gives each car `lives`, lets it roam (`Car::free`), takes a life for a spin or a fall and ends with one car left or at `BATTLE_LIMIT`; the tables are `tracks::ARENAS`. Battles are offline only.
- Network races for up to 4 people (`src/net.rs`): the host runs the race and the computer drivers, and each player's own
  car is simulated on their own computer. This keeps steering immediate but trusts the players, which suits games among friends.
