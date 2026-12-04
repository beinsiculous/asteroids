# Cake saucer review record

| Subject | Reviewer | Findings | Real | False | Policy rebuttals | Notable finding | Time |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| Encounter plan | Kimi | 2 | 2 | 0 | 0 | “The conditional swept-contact fallback can turn wraps and respawns into screen-wide hits” | ~11 min |
| Encounter plan | Gemini 4 Neon (High) | 10 | 9 | 1 | 0 | “120 px muzzle-clearance check ignores invulnerable ships in 2-player co-op” | 6 min 29 s |
| Native implementation | Kimi | 2 | 1 | 1 | 0 | “A final crumb death during a wave break can advance the wave after Game Over” | ~7 min |
| Native implementation | Gemini 4 Neon (High) | 5 | 1 | 3 | 1 | “Gating edge-triggered `started` saucer collisions on `inside_field` lets bullets pass through a visible onscreen saucer” | 6 min 43 s |
| Native implementation | DeepSeek | 4 | 4 | 0 | 0 | “A crumb can land a hit after its lifetime has expired” | ~12 min |
| Native repair | Kimi | 1 | 1 | 0 | 0 | “An ended offscreen saucer contact can consume a shot before its valid onscreen rock hit” | ~6 min |
| Native repair | Gemini 4 Neon (High) | 2 | 0 | 1 | 1 | “Fast horizontal shots crossing the field edge while grazing a barely-visible saucer can still pass through without scoring” | ~8 min |
| Dismissal and contact-order follow-up | Kimi | 1 | 1 | 0 | 0 | “Deferring ongoing saucer contacts breaks event-order hit resolution” | ~2 min |
| Final contact ordering | Kimi | 0 | 0 | 0 | 0 | “The revised resolver preserves collision order” | ~3 min |
| Paired web bundle release | Kimi | 1 | 1 | 0 | 0 | “The save-compatibility gate still certifies v8 instead of the v9 bundle being shipped” | ~3 min |
| Paired web bundle release | Gemini 4 Neon (High) | 3 | 0 | 3 | 0 | “Uninspected delta against N-1 bundles” | ~4 min |

Repair and site timings are rounded from the review snapshot to the completed response.

Jesse approved the proposed changes and chose implementation on December 4, 2026. The Gemini row counts the speculative interference with existing long-running tests as false after auditing those tests. The first two findings correctly identify verification and cleanup work. Their explanations of variable-size physics steps and lifetimes advancing during a settled pause do not match the engine. The previous registry can preserve the new achievement ID through its generic save map. The release still verifies that round trip.

Jesse approved the three reproduced native fixes and delegated the remaining routine review decisions. Gameplay regressions now cover the final life during the wave break, an ongoing saucer contact at the field edge, and contact before and after crumb expiry. Follow-up tests preserve the ordering of genuine contacts and allow click dismissal below the compact Achievements panel. The engine delivered direct saucer contacts with 16.7, 50 and 100 ms input frames. The four new sprite files were the only additions to each retained asset manifest, and all preexisting achievement IDs kept their definitions. The game v9 compatibility test uses its new WASM digest and the browser wrote a new game-over score without losing seeded legacy progress.
