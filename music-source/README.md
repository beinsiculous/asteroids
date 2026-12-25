# Meteor Sizzle

Original AI-authored F-sharp-minor space-rock for Meatieroids, CC0-1.0. No borrowed
melody, ostinato, recording or sample bank. The five-beat riff groups three plus two:
clipped repeated fifths answer falling phrases over a driving octave bass. Explicit
bass waveshaping (drive2.5,contour0,level0.65) supplies distortion before its filtered
sound enters the mix. Punchy drums and high lead answers complete the backing.
Bars1–8 introduce,9–16 expand register,17–24 reduce alternate lead bars and rhythm,
25–32 reprise; fills mark each eight-bar return. This is a distinct hook and
arrangement, not a transposition of another game's score.

160BPM, explicit5/4,480PPQ,32bars. Tempo375000us gives exactly60seconds. The actual
final EngineRoom bass note-off and loaded end_tick are76800; no cue extends it.
Every pitched backing/cue uses F#/A/C#/E, avoiding semitone/tritone clashes in every
section. Background EngineRoom/OrbitRiff/CometAnswer/Kick/Snare/Hat select no cue.
Production BeatPulse, source ownership and gameplay remain unchanged.

`meteor_sizzle.evil` and 8 original synth patch JSONs (plus built-in `maxwell`
kick/snare and `chiptune` hat drum-kit instruments) are editable MIDI Evil
sources. **Explicitly running compose.py replaces manual project/patch edits.**
The recipe is composition data, not another exporter or synthesizer.

All nine actions and legacy identifiers remain: timpani47 is a `Ring2`
(`FmCrystal` x `Pulse30`) pitch-swept plasma shot with waveshaper drive; tuba58
is a `saw`+`noise` sub-rock impact/thrust voice (`220 Hz`); trombone57 is a
`Ring` (`SquareTriangle` x `SawOdd`) metallic middle-rock shatter; trumpet56 is a
bright octave `triangle`+`FmCrystal` chime (`880 Hz`); hit55 is a `saw` +
`SquareTriangle` + `noise` crash chord with a beat-synced `SawUp` filter sweep
and drive. Backing instruments use a hard-sync waveshaped `grit_bass`, a
single-slave hard-sync `orbital_riff`, a `Ring2` `lead_answer`, `maxwell`
`Reactor Kick` / `Lab Snare`, and `chiptune` `HH-CL 8b`. Large, medium and small
share the 24-unit theme cursor. Sample voicing makes large one octave lower and
small one octave higher, preserving pitch classes and map contracts. Thrust uses
a short 65-tick note at velocity 48, versus 130-tick theme impacts at 118. Shots
use 120-tick positional units at 64. Crash/wave chords use 400 ticks; life is a
short high 240-tick note. Menu remains a quieter counter-line. Drum is
AtSongPosition and tiles every tick to 76800; theme/surge/crash/fanfare/life/jam
remain Loop, all Off. No shot cooldown/cap, thrust onset, source lifetime or
event ordering changes.

Render recipe: seed11800 plus instrument index, 32000 Hz, velocity127,
mastergain0.8, 720-tick render gates. All 44 WAVs are finite exact-key samples;
no offline resampling, loop points or truncation. Pitched bank zones declare
50 ms release and 0.42 s longest gate (actual maximum 400 ticks = 0.3125 s;
backing maximum 360 ticks); pitched sample gates last 0.5625 s plus 50 ms
release (19600 frames / 0.6125 s each). Percussion zones match their natural
one-shot lengths (`0.08/0.12`, `0.07/0.10`, `0.04/0.05`). Five triggered slots
(<8), one layer/key (<6), 1,673,240-byte bank (<4MiB), 14,010-byte MIDI
(<256KiB). Measured peak backing is five voices. Every declared slot and exact
key is validated.

## Rebuild and install

From games/asteroids with the usual sibling engine/MIDI Evil layout:

```sh
python3 music-source/compose.py
python3 music-source/build.py /tmp/asteroids-final-a
python3 music-source/build.py /tmp/asteroids-final-b
cmp /tmp/asteroids-final-a/ai_meatieroids.mid /tmp/asteroids-final-b/ai_meatieroids.mid
cmp /tmp/asteroids-final-a/ai_meatieroids.sf2 /tmp/asteroids-final-b/ai_meatieroids.sf2
cp /tmp/asteroids-final-a/ai_meatieroids.mid assets/ai/music/ai_meatieroids.mid
cp /tmp/asteroids-final-a/ai_meatieroids.sf2 assets/soundfonts/ai_meatieroids.sf2
cargo run --manifest-path ../../insiculous_2d/Cargo.toml -p editor --example remap_soundfont -- \
  assets ai/music/ai_meatieroids.mid soundfonts/ai_meatieroids.sf2 \
  'Original AI composition and MIDI Evil synthesis for Be Insiculous, 2026' CC0-1.0
```

Retain the existing sidecar through export. Native SongDocument remapping owns
map/fingerprint/provenance serialization and validates every declared preset/key
and loaded Conductor. Remove the retired bank only after closure validation.
`build.py` and `scripts/prepare_soundfont.sh` are thin shared-helper wrappers;
default output is ignored music-source/rendered/, never runtime assets. No third-party
bank fallback. New bank LICENSE records original CC0 synthesis and its SHA256.

Shared builder pinned to7c8fed0, actual engine HEAD
d6fe15caee2dd1ae9af1fa988d2db8944bfc9fad (test-cache followup). Engine packer/remap/
audition baseline3623e73c04906f6a4d601908c366c1bc5b6b6f5d. MIDI Evil exporter baseline
46ae908; approved baseline3d061afafc64c71266e643271cb25ee88f4e84e8; previous batch
fc2713a6c18986b68f53c96305d3ea455f8dbd4a; actual revision used here
2d7409276f8c4f558fde0a8489dcfb470503c426. Python3.12.3,Rust1.94.0,x86_64Linux,
existing Cargo.lock. Two final clean builds match all47outputs byte-for-byte;
no cross-platform floating-point identity claim. Runtime uses only committed assets.

Historical editor scores require the original bank and LICENSE together, not a
retarget to this synthesis. Pre-migration3f200b212bb59ce91f4ea90bd90dbbeb038b8ba0
retains that closure. Restore separately, for example:

```sh
git worktree add --detach /tmp/meatieroids-historical 3f200b212bb59ce91f4ea90bd90dbbeb038b8ba0
```

Use that worktree's assets in the editor/audition; building the detached game also
needs its usual relative engine layout. AI prefixes/quarantine remain in place.

## Synthetic auditions

```sh
python3 music-source/preview.py
```

The11authored TSVs (idle,sparse and nine actions) are editable read-only inputs.
Only ignored previews/dense.tsv is generated. Each demo requires nonempty finite
0..7.9s timestamps for its8second render and full100ms onset windows; all demos
validate before any render. Idle is intentionally empty and exempt. The script
checks identical action/idle stereoPCM16 formats and lengths before subtraction.

Real engine Conductor with production limiter and unity buses produces121second
idle/sparse/dense.wav and logs, crossing two complete loops. Dense stresses two-player
20Hz shot bursts with recovery gaps and repeated thrust onsets, plus every impact,
crash,reward and menu action. demo-idle and demo-ACTION/isolated-ACTION WAVs/logs
cover all nine actions at final gain. Mix-minus-identical-idle is linear only with
both limiters inactive; PCM16 subtraction adds at most one quantization step.
Metrics use actual TSV timestamps for first100ms cue/backing RMS. These are synthetic
event mixes, not captured gameplay or listening approval; no normalization.

Conservative dense voice estimates: two20Hz shot streams and93.75ms gates plus50ms
release need at most six shot voices. Heavy slot needs two thrust voices plus one
impact; middle one. Bright slot has one impact,three wave,one life andone menu
(six); crash two. All below24. Background voices use separate channels. Required
clipping,limiting,nonfinite,rejected,late,stale and silent counters stay zero.
The closure test isolates each action in a fresh Conductor with music0/sfx1 and
4096stereo frames, asserting finite unclipped PCM and energy>0.0001: a signal check
within~93ms, not proof of perceived audibility. Impact/reward versus shot/thrust
levels are reviewable in the isolated metrics and recordings.

Website release paths from src/web_entry.rs: game meatieroids v7 and editor
asteroids v6. Matching bundles and content are prepared in insiculous_web for
its dev/main merges.

## Runtime SHA256

- `ai/music/ai_meatieroids.mid`: `f4eb1e976212cb33939167663c24105817536ee08532ffe9aed808f5f96e1916`
- `soundfonts/ai_meatieroids.sf2`: `5372db390df155e067e2d8fe3afbe4b95767362a40396d17961d2b9a0b713330`
