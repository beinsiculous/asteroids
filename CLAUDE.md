# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo run                     # play the game
cargo run --features editor   # run the game inside the engine's scene editor
cargo build                   # compile check
cargo test                    # run the headless suite
cargo test <test_name>        # run a single test
```

The game depends on the `insiculous_2d` engine by relative path (`../../insiculous_2d`); both checkouts must sit side by side or nothing builds. Engine crates used: `engine_core` (always) and `editor_integration` (only behind the `editor` cargo feature). `glam` and `log` are the only other dependencies; the tests add `image` and the engine's `music_midi`.

## Architecture

This is a single-crate game (`insiculous_asteroids`, shown to players as **Meatieroids**) built on the in-house `insiculous_2d` ECS engine. `AsteroidsGame` (in `src/types.rs`) implements the engine's `Game` trait in `src/lib.rs` — `init()` loads the font and the synced sheets and spawns only the star tiles (ships and meatieroids spawn fresh in `start_game()` because ship count depends on the picked mode); achievements register in `register_achievements()`, which the engine calls before the window opens, and `cargo run -- --achievements-manifest <path>` exports the list. With `--features editor` the identical game runs inside the engine's scene editor via `editor_integration::run_game_with_editor`, and at `/playground/meatieroids/` in the browser (the same feature, built by the engine's `build_wasm.sh --kind editor` and served from the site); no game code changes between the modes.

**State machine drives everything.** `GameState` (types.rs) dispatches the title, mode select, and achievements to `menu.rs`. Playing and GameOver fall through to `update_gameplay()` in `gameplay/mod.rs`, which coordinates ship control, physics, rock hits and waves, saucer flybys, and match lifecycle. Matches run until every ship is out of lives. `gameplay/flow.rs` owns starting, finishing, returning to the title, scoring and extra lives.

**Everything is a sprite off a synced sheet** (`art.rs` holds one `SheetSpec` per sheet, the clip names, one draw depth per role and the colours; `art_tests.rs` re-measures every number from the PNGs). Back to front: the night is the clear colour (devil's-food `#241418`, decoded to linear by `night_clear_color()`), then the star `Tilemap` on its transparent ground, then the meatieroids, shots and pans. The game draws no lines of its own except F1's collider overlay. **The pan is drawn in sixteen headings**: its body's rotation is locked, `ShipState.heading` (radians, kept in [0, 2π)) turns, and the pure `ship_pose(heading, thrusting, play_time)` picks the nearest drawn heading's `idle_NN`/`thrust_NN` clip and a frame from the match clock, written onto the sprite every frame (`playing = false`). **Thrust and fire follow the drawn heading** (`heading_direction`), so a shot leaves in one of sixteen directions. **A meatieroid's roll is drawn**: his body's rotation is locked and he loops `tumble`, a whole somersault baked from his model, so the light stays on one side of him. `spawning::Tumble` gives each rock its own pace (`TUMBLE_SECONDS`), direction and starting frame, set once on his copy of the clip at spawn. A wave's meatieroid comes in tumbling; a split's children run `attack` → `tumble`, starting it face on. The sheets also hold `idle`, which no code plays. A shattered meatieroid's `die` and a lost life's `crash` are detached one-shots kept in `transient_visuals`, ended by a restart or a quit.

**The game steps physics itself.** `AsteroidsGame` owns a `PhysicsSystem` (`PhysicsConfig::space()` — zero gravity) and calls `self.physics.update(ctx.world, ctx.delta_time)` inside `update_gameplay()`, followed by a single `take_collision_events()` drain shared by all consumers; stray bullets expire in the engine's frame tail (`ecs::LifetimeSystem`), which runs after the game's update — the game owns no lifetime system. Body recipes (spawning.rs):
- **Ship**: dynamic, **rotation locked**, all damping zero, **sensor** circle collider (radius 11, centered on the bowl) — meatieroids must never physically deflect a ship, and co-op ships pass through each other. Flight model is the pure `integrate_ship` in gameplay/ship.rs: read rapier velocity, integrate thrust along the drawn heading/drag/clamp, push back with ONE `set_velocity` per frame.
- **Meatieroids**: solid dynamic bodies, restitution 1.0 / friction 0.0 — they bounce elastically off each other, **rotation locked**. The circle collider is the drawn round body (29.5 / 18.5 / 11.5); the arms and fists are drawn, not collided. A split's children are placed along the unjittered fan (`split_offset`) so siblings are born clear of each other.
- **Shots**: dynamic sensors (radius 4) with a `Lifetime` (1.1 s ≈ under one screen crossing); a shot expiring via lifetime counts as a miss and resets that ship's sharpshooter streak (`prune_expired_bullets`). The drawn peppercorn leads a downward trail, so a shot's rotation is its bearing − 90°, written ONCE at spawn: physics reads a later change to `Transform2D.rotation` as an outside edit and teleports the body.

Player shots use the physics event list to hit rocks and the visible cake saucer. Each bullet and target scores at most once per frame. Only rocks and the saucer are eligible targets. Ships use a circle overlap for rocks so contact during mercy can become lethal when mercy expires. Burnt crumbs use a swept circle against ship positions recorded around the same physics step, before respawn and wrap. Grazing contacts between samples count, while teleports never produce a sweep across the field. Rock and crumb contacts are resolved together before applying ship deaths.

**Determinism convention: no RNG.** Every random-looking decision (speeds, tumbles, spawn points, split jitter) draws from `hash_f32` over a monotonic seed stream (`next_seed()` / `spawn_counter`). Wave rocks spawn on the window border via `spawn_position`, which walks 8 evenly spaced perimeter candidates from a hashed start and takes the first that clears `SAFE_SPAWN_DIST` (160 px) from every live ship, else the roomiest.

**Screen wrap** (`wrap_entities` / pure `wrap_position`): toroidal field with a per-entity margin, across and up — the farthest drawn pixel (the pan’s plume; a meatieroid's fist to the side and his body above, or he would hide over the top for seconds) — so entities fully exit before re-entering. The native window is fixed at 800 × 600 (`main.rs`, the bare game only) because wrap, spawns and the stars all read that field. Writing `Transform2D.position` on a live dynamic body is a rapier teleport that preserves velocity (GPP-09) — proven by a sim test. Wrapping also runs during GameOver so leftover rocks keep circling behind the overlay.

**2-player co-op** (`GameMode::TwoPlayerCoop`): two ships share one rock field but keep per-ship lives, scores, bullets, streaks, and i-frames (`ShipState`; `entity: Option<EntityId>` becomes `None` when that ship is out — the survivor plays on; the match ends only when `coop_over` says every ship is done). Input goes through `ctx.players`: co-op ship `index` reads `PlayerId(index)`; single player merges P1+P2 (either keyboard cluster or pad flies the lone ship). Turn is `-move_x`, thrust is `move_y > 0`, MoveUp or the touch climb (`Custom(3)`), fire is a fresh Action1. The seat fixes depth, burst color and peppercorn type through `Pilot::for_ship`. P1 fires black peppercorns and P2 fires white ones.

The engine's creator (`players_menu::Wardrobe`, `with_codes`) asks for letters, a color, a look
and gear before a profile's first match: `start_when_players_are_ready` stands between the menu and
the match, and `update.begin` starts it once everybody is ready. Pause changes the looks of local
players in the current mode, and a new code waits for the next match (`begin_match`). The engine
filters out remote seats. Run the wardrobe update before handling game input and keep the pause
clock stopped while editing. Call a player by `ctx.identities.label` and `.color`, never by a seat
number. `Wardrobe::label` is the longer name beside it, hidden while a Party Room shares the
screen. The editor uses a temporary roster. On the site players live on the site's profile, and
those saved before that in `beinsiculous.games.meatieroids.players` are only read. A native build keeps
`meatieroids.players.json`. `list_wardrobe` lists the same looks for the site's player page. Scores and
achievements stay in the existing device slots.

`src/wardrobe.rs` pairs a dish from `DISHES` with a mitt from `MITTS` (`Pan`). A mitt is one sheet worn
over any pan (`WornSprite`), so a new dish costs one sheet: every dish and mitt keeps the required
spaghetti's grid and clip timeline. A missing optional sheet removes that choice and displays a notice. The
ids `skillet` and `wok` are what players saved before the pans changed dishes, so they stay. A change
dresses the live ship and the short-lived crash (`Pan::dress`), leaving transforms, heading, clip time, protection, shots
and scores as they are. In co-op each ship carries its pilot's letters, which track positions at the
seams and separate when ships overlap.

**Editor naming:** every spawned entity gets a `Name` component ("Frying Saucer", "Shot", "Meatieroid Large #7") so the editor hierarchy is readable — keep this when adding entities.

**Coordinate and scale conventions (the main trap):**
- World origin is screen center; window is 800×600 (`WIN_W`/`WIN_H`).
- The renderer multiplies `Transform2D.scale` by `RENDER_UNIT = 80.0` to get pixel size — every sprite's scale is its `SheetSpec::scale()`, which draws the sheet at 1×. Pixel snap is on.
- Collider shapes use **absolute pixels** and ignore `Transform2D.scale` entirely. Sprites and colliders are sized through different paths, so they can silently diverge — `F1` in-game (or `C` in the editor) overlays magenta collider outlines to check, and `art_tests.rs` holds the numbers to the pixels. Note the deliberate mismatches: the ship's collider (11) inside its drawn hull, and the meatieroids' arms and fists outside their body circles.

**All tuning lives in `src/constants.rs`** (speeds, radii, split/wave tables, achievement thresholds), what is measured from the art lives in `src/art.rs`, and all entity creation lives in `src/spawning.rs`, spawned from those. Asteroid size tables (`ASTEROID_RADII/SCORES/SPEED_RANGES`) are indexed by `AsteroidSize::idx()` — keep index order Large, Medium, Small.

**Chaos modes** (engine `ChaosMode`, picked on the ModeSelect screen and mirrored into `ctx.chaos_mode`): Insane = rock speeds ×1.6 and respawn i-frames halved; Ridiculous = large rocks split into 3 (not 2) and +1 rock per wave; Insiculous = both (`is_insane()`/`is_ridiculous()` both fire). `ChaosTheme::for_mode` colours the menus and the banner, and scales the particle counts.

**Achievements.** The game registers twelve achievements in `achievements.rs` before the window opens. `cargo run -- --achievements-manifest <path>` exports the list. The native page uses `DISPLAY_SECTIONS` to show Wave Milestones and Score on the left and Skill on the right, including UFO Hunter for shooting down the saucer. Sharpshooter counts consecutive hits against the saucer and the rocks. Close Call and Double Tap count rock kills. Every 10,000 points earns an extra life for the ship that scored them.

**Pause** is the engine `PauseMenu`, gated to `GameState::Playing` only. While paused the whole update is frozen; the engine holds the sprites still, and only F1's overlay is re-emitted.

**Paths:** `engine_core::game_root!()` anchors everything, so `cargo run` works from any cwd. Assets in `assets/` (`fonts/font.ttf`, the synced `sprites/`, the song under `ai/music/` and its bank under `soundfonts/`); achievements persist to `saves/asteroids_achievements.json`, input bindings to `saves/input_settings.json`.

**Tests** are headless. `src/saucer_tests.rs` covers the encounter, board edges, solo and co-op impact and scoring, pause and cleanup, and the native achievement layout through the real frame loop. `art_tests.rs` measures the pinned art, and `test_support.rs` provides shared `GameHarness` fixtures. Keep mathematical rules pure so edge cases can be tested without a window.

## The Deion Re-skin (Phase G): Meatieroids

The asteroids are **roided-out flexing meatballs** in three sizes. Their children are born flexing. The **Frying Saucer** carries a meatball dish: spaghetti, ravioli, Swedish meatballs or a meatball sub, with an optional oven mitt over its rear handle. Both pilots can use any of them. A new dish has to be a meatball dish (Jesse, 2026-12-29). The game retains its existing score and save keys. The site serves **Meatieroids** at `/games/meatieroids/` and redirects the former `/games/asteroids/`. Web saves use `beinsiculous.games.meatieroids.*` and also read the former `beinsiculous.games.asteroids.*` keys at boot.

Dr. Maxwell's cake saucer alternates sides and cycles three flight lanes on a match clock independent of waves. It aims burnt crumbs at a vulnerable pilot only when every live ship is clear of the muzzle. The saucer is worth 350 points to the pilot who hits it. The saucer and its crumbs retire when they leave the field. Crumbs can outlast a destroyed saucer, but pause freezes flight and timers, and restart, title, or GameOver clears the encounter.

- Style SSOT: `deion_assets/DEION_STYLE.md` via the `deion_assets -> ../../deion_assets` symlink (the working set's layout — the Cargo path dep `../../insiculous_2d` already requires it). The game ships at 1×, pixel-snapped; never fake a footprint via `Transform2D.scale` (physics ignores it).
- Runtime assets arrive ONLY via the deion_assets sync copy into `assets/sprites/` (`python3 deion_assets/scripts/sync_sprites.py .`, pinned in `sync.list`) — never symlink or hand-copy art in. AI art is quarantined (`ai_` prefix) under the release policy in §6 of `deion_assets/DEION_STYLE.md`. `deion_assets/scripts/check_no_ai_assets.sh` must pass on any paid release's asset tree. Sheet clip names are the stable API between art and code.

## Music (Meteor Sizzle)

Meatieroids plays original AI-authored F-sharp-minor five-beat space-rock through
`GameMusic` and the engine conductor. The editable project, original patches,
recipes and full build/install/audition commands live in `music-source/README.md`.
The game's moments, counts and source lifecycle remain unchanged.

- **The song** is `assets/ai/music/ai_meatieroids.mid` and its native-save sidecar:
  32 bars of explicit5/4,160BPM480PPQ, exactly60seconds. The final EngineRoom bass
  note ends at76800ticks; no cue extends it. Original riff, lead answers, distorted
  bass and drums vary through A/B/break/reprise with fills. All pitched material
  uses F#/A/C#/E to support arbitrary asynchronous cues.
- **AI quarantine stays**: `ai/music` and `ai_` prefixes remain until human approval.
  The native SongDocument remapper saves the sidecar/fingerprint/provenance and
  validates every declared preset/key; never hand-edit that map.
- **The background** starts at init and continues through menus, pause and game
  over. Its EngineRoom/OrbitRiff/CometAnswer/Kick/Snare/Hat names select no cue part.
- **Nine bindings, two source kinds**, every part `quantize: Off` (a quantized trigger in the
  loop's last beat would be parked on the seam and dropped):

  | binding | moment | part (mode) | instrument | source |
  |---|---|---|---|---|
  | `shot` | a ship fires (`update_firing`), once a shot | `drum` (AtSongPosition) | timpani | the ship's own |
  | `large` | a large meatieroid broken (`shatter_asteroid`, right after the destroy) | `theme` (Loop) | tuba | the game's — the meatieroid is gone in that call and its note rings on |
  | `medium` | a medium meatieroid broken | `theme` (Loop) | trombone | the game's |
  | `small` | a small meatieroid broken | `theme` (Loop) | trumpet | the game's |
  | `thrust` | a ship's thrust starting (`update_ship_control`, the rising edge) | `surge` (Loop, one short low note) | tuba | the ship's own |
  | `crash` | a ship lost (`kill_ship`) | `crash` (Loop, one chord) | orchestra hit | the game's |
  | `wave` | the next wave arriving (`check_wave_clear`'s spawn edge) | `fanfare` (Loop, one chord) | trumpet | the game's |
  | `life` | an extra ship (`award_points`'s count, sounded by the break that earned it) | `life` (Loop, one short high note) | trumpet | the game's |
  | `menu` | a move in the pause menu | `jam` (Loop, the counter-line) | trumpet | the menu's |

  The three sizes walk **one** original theme with a shared cursor. The legacy
  tuba/trombone/trumpet identifiers now carry low saw thuds, middle filtered square
  impacts and bright octave triangles. Large sounds lower/heavier; small brighter.
  `Loop` plays one unit (notes at one tick) per trigger. Positional shots use dry,
  restrained120tick units tiling the full loop; there is no rest where a shot vanishes.
  Holding thrust sends nothing more, and releasing sends nothing. **No hyperspace binding**: the
  game has no hyperspace. There is no saucer attack or destruction cue. No binding for a
  wave's clear edge (the two-second breath is the signal; the fanfare lands with the rocks), a
  shot expiring, a meatieroid bounce or a close call.
- **The sources' lifecycle.** The ships wrap around the field and keep their sound sources. The saucer and crumbs can leave the field and carry no sound source. A ship's last life
  despawns it in `kill_ship`, ending its source in that frame's tail; a surviving ship is
  teleported and keeps its source. A meatieroid is never a source; the game's is never ended.
- **The order within a frame** is `update_gameplay`'s: each ship's thrust then its shot
  (`update_ship_control`, in ship order), the breaks in the hit pairs' order (with a `life` inside
  the break that earned it), the crashes, the wave. `Music.triggered`, built only in tests,
  records the frame's calls.
- **A match start decides by the song in the slot** (`GameMusic::restart`, at the end of
  `start_game`, which every match start takes): none → requested again; the game's own → back to
  its top; another song (the Conductor panel's audition in the editor) → left alone. The counts run
  for the session; a match start never resets them.
- **The pause menu keeps the engine's labels**, and its hint says nothing of the jam: a hint that
  does overflows the engine's 300 px pause panel (insiculous_2d#202), and the text waits on that.
  Only the pause menu jams.
- **No recorded fallback.** A song that cannot play is logged once at `error` ("meatieroids: the
  song could not play: …"), every trigger is refused and counted, and the game is as silent as it
  was before it had music; each match start asks again.
- **Telemetry**: every five seconds a `conductor=on …` line with the game's `shots`, `broken` (the
  three sizes summed, then `large`, `medium` and `small`), `thrusts`, `crashes`, `waves`, `lives`,
  `jam_units` and `refused`, at `info` when asked — `?telemetry=1` on the web page,
  `MEATIEROIDS_TELEMETRY=1` natively. `init` ends with `meatieroids: init complete`, the line the
  boot measurement stops on.
- **The bank** is `assets/soundfonts/ai_meatieroids.sf2`: original CC0 MIDI Evil
  synthesis, finite nonlooping exact-key zones, no third-party samples. Legacy slots
  timpani47/tuba58/trombone57/trumpet56/hit55 remain loadable. Shots and thrust are
  quiet and short; crash is a distinct low chord; wave/life are bright rewards.
  `scripts/prepare_soundfont.sh` delegates through thin `music-source/build.py` to
  the shared engine builder. Bank<4MiB,MIDI<256KiB,five triggered slots,one layer/key.
  All assets preload on the web. Historical editor scores need their original
  bank/LICENSE restored separately from3f200b2, not retargeted to new synthesis.
- **Settings:** the engine's shared `SettingsMenu` opens from the title row and from the pause
  menu, both built from `settings_descriptor()` in `menu.rs`, which names what each
  `GameAction` does here. `main.rs` and the non-editor half of `web_entry.rs` name the studio
  slot and the `meatieroids` game slot. The title's Settings row answers to this machine's
  devices only (`MenuInput::read_local_title_confirm`), never to a Party Room guest. `settings_tests.rs`
  holds it.
- The build with the meatball dishes is `/games/meatieroids/v22/`; the next is v23. The editor with them
  is `/playground/asteroids/v14/`; its next build is v15. The matching site content and bundles
  are prepared in `insiculous_web`. Its dev/main merges deploy staging/production.
  Keep the current and previous versions on the site for deploy overlap and rollback; older releases live in Git history. The four-place checklists in
  `src/web_entry.rs` must agree for every later release.

## Work tracking

Open work lives on the **Studio Board** (https://github.com/orgs/beinsiculous/projects/1)
as issues in this repo. **Always pass `-R beinsiculous/asteroids`** — a bare `gh` command
resolves against the session's working directory, which is often the working-set root, so
it lists and files against the wrong repository.

```sh
gh issue list -R beinsiculous/asteroids
gh api repos/beinsiculous/asteroids/milestones --jq '.[] | "\(.title): \(.description)"'
```

Issues are grouped into **sprint milestones**; each description records the batch's
internal order and its gates. Take the next unblocked issue in a sprint, not an arbitrary
one. Claim by assigning yourself; close with `fixes beinsiculous/asteroids#N` in the commit.

**Unfinished work becomes an issue.** Anything you don't finish — work you deferred, debt
you created, a follow-up you spotted — is filed before you report done. Never buried in a
doc, never left as a bare `TODO:`, never dropped. The `file-issue` skill carries the shape;
`sprint-planning` groups issues into shippable batches.

## Review workflow

- The adversarial-review skill lives in `.claude/skills/`.
- Approved plans go to `review/<subject>/plan.md` — `review/` is shared by every session at once, so claim your own `review/<subject>` with a plain `mkdir review/<subject>` (no `-p`: an existing directory belongs to another session and is never touched) — and are reviewed via `scripts/request-review.sh plan review/<subject>/plan.md --reviewer=kimi` BEFORE implementation.
- Commits over 100 changed lines are gated by `scripts/commit-review-hook.sh`; `ADV_REVIEWED=1` asserts a code-mode review actually happened and is not a skip. Skipping is the developer's call, made in the last lines of the commit message (`Adversarial-Review-Skipped: <reason over 10 characters>` and `Skip-Signed-Off-By: <name>`); an agent never writes those trailers — it asks instead.
- `review/` holds gitignored transients.
- NOTE: `scripts/request-review.sh` and `scripts/commit-review-hook.sh` are copies — the canonical ones live in the working-set root, not in `insiculous_2d`. Never edit a copy: fix the root's and re-copy, and `scripts/check-skill-parity.sh` there reports any repo that drifted.
