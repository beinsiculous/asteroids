# Meatieroids

Pilot the **Frying Saucer** through a belt of flexing meatballs in the Deion universe. Turn the pouring lip toward a meatieroid and fire a peppercorn. Large ones split into smaller, angrier meatballs. Dodge the crumbs from Dr. Maxwell’s cake saucer or shoot it down for 350 points. Play solo or share the screen in co-op through endless waves and four chaos modes.

Built on the [insiculous_2d](../../insiculous_2d) engine for game 5 of the 20 Games Challenge. The site serves Meatieroids at `/games/meatieroids/`. The old `/games/asteroids/` address redirects there.

## Players

Choose **1 Player** or **2 Player Co-op** to fly immediately as a guest on a fresh device. To keep an outfit, open **Players** on the title screen. Select a seat, choose **New player**, and type a name or pick letters with the controller. Choose a sunny skillet or dumpling wok, try on a striped or polka-dot oven mitt, then choose **Apply**. Picking a profile already in the other seat swaps the pilots and leaves the controls in place.

Press **Esc** or **Start** during flight and choose **Players** to change gear. Choose **None** to take the mitt off. **Cancel** discards the whole edit. Turn animation off to step through each heading by hand. P1 and P2 labels follow the ships even in matching outfits.

Names and outfits stay in this game on this device or browser. Guests keep an outfit for the session. A save warning tells you when changes will only last until you leave. Rename or delete a profile from the title screen. Scores and achievements stay with the device.

## Running

Requires the engine checked out side by side (`../../insiculous_2d` — the Cargo path dependency and the `deion_assets` symlink both assume it).

```bash
cargo run                     # play (the window is a fixed 800 x 600)
cargo run --features editor   # play inside the engine's scene editor
cargo test                    # run the headless suite
```

The same build runs in the browser at [beinsiculous.com/playground/meatieroids/](https://beinsiculous.com/playground/meatieroids/): the game inside the editor, layout only — the rules are compiled in and nothing you change there persists.

## Controls

On a touch screen the controls are on the screen: left and right, Thrust and Fire, beside Menu, which pauses or goes back. Tap a menu row to choose it.

| Action | P1 keyboard | P2 keyboard | Gamepad (per player) |
|---|---|---|---|
| Rotate | A / D | ← / → | Left stick / d-pad X |
| Thrust | W (or stick up) | ↑ (or stick up) | Stick/d-pad up |
| Fire | Space | Enter | A |
| Pause | Esc | Esc | Start |
| Menus | W/S + confirm | ↑/↓ + confirm | D-pad + A |

In single player, either keyboard cluster or pad flies the ship. In co-op P1 fires black peppercorns and P2 fires white peppercorns. Both can pick either pan. Bindings persist to `saves/input_settings.json`. `F1` toggles the collider overlay.

## Mechanics

- **Waves**: start at 4 large meatieroids, +1 per wave (cap 9), spawned on the screen border never closer than 160 px to any ship. 2-second breather between waves.
- **Splitting**: Large → 2 Medium → 2 Small → gone. Scores 20 / 50 / 100 (small ones are the hardest targets, so they pay the most). Children are born flexing, fanned out and faster than the parent.
- **Flight**: the ship turns smoothly and is drawn on the nearest of sixteen headings; thrust and shots follow the drawn heading. Thrust + drag + speed clamp, classic drift. Max 4 live shots per ship, shots expire after ~one screen crossing (an expired shot is a "miss" for streak purposes).
- **Hits**: a meatieroid collides as its round body; its arms and fists are drawn, not collided.
- **Lives**: 3 per ship, +1 every 10,000 points (per ship). A lost life plays the pan’s crash; the respawn grants 3 s of blinking invincibility. In co-op each ship keeps its own lives and score; the match ends only when everyone is out.
- **Chaos modes**: Normal — the classic belt. Insane — meatballs 60% faster, respawn mercy halved. Ridiculous — large ones burst into *three* and every wave brings an extra one. Insiculous — all of the above.
- **Achievements** (12): wave-5 milestone per chaos mode, 10k/30k score tiers, Sharpshooter (10-hit streak), Close Call (a bust within 60 px), Untouchable (3 deathless waves), Double Tap (2 busts in 0.5 s), Living on the Edge (wave 5 on your last ship), UFO Hunter (shoot down the cake saucer). Saved to `saves/asteroids_achievements.json`.

## The art

The meatieroids are baked from a 3D model, somersault included, and both pans and their mitts, the shots and the star tile are drawn in Aseprite, all in `deion_assets` (style SSOT `deion_assets/DEION_STYLE.md`, via the repo-root symlink) and arrive only through the sync into `assets/sprites/` (`assets/sprites/sync.list` pins the commit). Everything ships at 1×, pixel-snapped: one art pixel is one world pixel. The art is AI-drawn and quarantined (`ai_` prefix): it may ship in free builds, never in paid ones, until a person's cleanup pass.

The handle points aft. The pouring lip marks the firing direction in all sixteen headings. The mitt goes down with the handle in a crash and returns on the next ship.

### Open questions

- Meatball 'roid-rage behaviors: do small ones charge the ship? Flex taunts beyond the split?

Answered questions move up into the theme spec above and get DELETED from this list (live-docs convention).
