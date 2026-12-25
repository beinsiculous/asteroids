#!/usr/bin/env python3
"""Author Meteor Sizzle; explicit regeneration replaces edited project/patch sources."""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def note(key, tick, duration=90, velocity=96):
    return dict(pitch=key, start_tick=tick, duration_ticks=duration, velocity=velocity)


def osc(waveform, frequency=440.0, amplitude=1.0, detune_cents=0.0):
    return dict(
        waveform=waveform,
        start_frequency_hz=frequency,
        end_frequency_hz=frequency,
        amplitude=amplitude,
        detune_cents=detune_cents,
    )


def env(attack, decay, sustain, release=0.05):
    return dict(
        attack_seconds=attack,
        decay_seconds=decay,
        sustain_level=sustain,
        release_seconds=release,
    )


def low_pass(cutoff_hz, envelope_amount, resonance, stages=4, key_tracking_ratio=0.6):
    return dict(
        mode='low_pass',
        cutoff_hz=cutoff_hz,
        envelope_amount=envelope_amount,
        resonance=resonance,
        stages=stages,
        key_tracking=True,
        key_tracking_ratio=key_tracking_ratio,
    )


def synth_patch(name, seed, gain, envelope, **extra):
    patch = dict(
        name=name,
        sample_rate=32000,
        seed=seed,
        gain=gain,
        duration_seconds=1.0,
        pitch_tracking=True,
        envelope=envelope,
    )
    patch.update(extra)
    return patch


def main():
    # Original NanoStudio-derived synthesis specs: keep exact MIDI programs, keys, and timings.
    patch_specs = [
        (
            'grit_bass',
            0,
            synth_patch(
                'grit_bass',
                11800,
                0.25,
                env(0.002, 0.16, 0.10),
                oscillator_mode='sync',
                oscillators=[osc('saw', 440.0, 1.0)],
                sync=dict(ratio=1.28, modulation_octaves=True, dc_block_hz=10.0),
                filter=low_pass(1350.0, 1.3, 0.34, stages=4, key_tracking_ratio=0.75),
                filter_envelope=env(0.002, 0.15, 0.12),
                waveshaper=dict(drive=2.6, contour=0.0, level=0.62),
            ),
        ),
        (
            'orbital_riff',
            1,
            synth_patch(
                'orbital_riff',
                11801,
                0.19,
                env(0.002, 0.18, 0.16),
                oscillator_mode='sync',
                oscillators=[osc('saw', 440.0, 0.88)],
                sync=dict(ratio=3.1, modulation_octaves=True, dc_block_hz=15.0),
                filter=low_pass(2900.0, 1.25, 0.28, stages=4, key_tracking_ratio=0.55),
                filter_envelope=env(0.003, 0.18, 0.20),
                aux_envelope=dict(
                    envelope=env(0.008, 0.16, 0.15),
                    sync_ratio_depth=0.42,
                ),
            ),
        ),
        (
            'lead_answer',
            2,
            synth_patch(
                'lead_answer',
                11802,
                0.20,
                env(0.002, 0.20, 0.0),
                oscillator_mode='ring2',
                oscillators=[
                    osc('triangle', 440.0, 0.85),
                    osc('sine3', 440.0, 0.72, detune_cents=700.0),
                ],
                filter=low_pass(3200.0, 1.1, 0.24, stages=4, key_tracking_ratio=0.6),
                lfo=dict(
                    rate_hz=7.2,
                    destination='pitch',
                    waveform='sine',
                    depth_cents=18.0,
                ),
            ),
        ),
        (
            'dry_shot',
            47,
            synth_patch(
                'dry_shot',
                11806,
                0.95,
                env(0.001, 0.085, 0.0),
                oscillator_mode='ring2',
                oscillators=[
                    osc('fm_crystal', 440.0, 0.92),
                    osc('pulse30', 440.0, 0.88, detune_cents=500.0),
                ],
                filter=low_pass(3400.0, 1.5, 0.30, stages=2, key_tracking_ratio=0.5),
                aux_envelope=dict(
                    envelope=env(0.001, 0.075, 0.0, release=0.04),
                    pitch_depth_cents=-750.0,
                ),
                waveshaper=dict(drive=2.6, contour=0.0, level=0.88),
            ),
        ),
        (
            'heavy_rock',
            58,
            synth_patch(
                'heavy_rock',
                11807,
                0.56,
                env(0.002, 0.19, 0.0),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw', 220.0, 0.88),
                    osc('noise', 220.0, 0.34),
                ],
                filter=low_pass(980.0, 1.6, 0.38, stages=4, key_tracking_ratio=0.7),
                filter_envelope=env(0.002, 0.18, 0.0),
                waveshaper=dict(drive=2.0, contour=0.0, level=0.70),
            ),
        ),
        (
            'middle_rock',
            57,
            synth_patch(
                'middle_rock',
                11808,
                0.64,
                env(0.002, 0.14, 0.0),
                oscillator_mode='ring',
                oscillators=[
                    osc('square_triangle', 440.0, 0.86, detune_cents=700.0),
                    osc('saw_odd', 440.0, 0.84),
                ],
                filter=low_pass(2100.0, 1.5, 0.34, stages=4, key_tracking_ratio=0.6),
                filter_envelope=env(0.002, 0.14, 0.0),
                waveshaper=dict(drive=1.6, contour=0.0, level=0.72),
            ),
        ),
        (
            'bright_rock',
            56,
            synth_patch(
                'bright_rock',
                11809,
                0.66,
                env(0.002, 0.18, 0.18),
                oscillator_mode='mix',
                oscillators=[
                    osc('triangle', 880.0, 0.78),
                    osc('fm_crystal', 880.0, 0.44, detune_cents=6.0),
                ],
                filter=low_pass(3600.0, 1.3, 0.28, stages=4, key_tracking_ratio=0.55),
                aux_envelope=dict(
                    envelope=env(0.012, 0.16, 0.0),
                    pitch_depth_cents=220.0,
                ),
            ),
        ),
        (
            'ship_crash',
            55,
            synth_patch(
                'ship_crash',
                11810,
                0.48,
                env(0.002, 0.28, 0.14),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw', 440.0, 0.64),
                    osc('square_triangle', 440.0, 0.52, detune_cents=700.0),
                    osc('noise', 440.0, 0.52),
                ],
                filter=low_pass(520.0, 2.6, 0.54, stages=4, key_tracking_ratio=0.5),
                filter_envelope=env(0.003, 0.28, 0.15),
                lfo=dict(
                    rate_hz=2.67,
                    beats_per_cycle=1.0,
                    phase_sync='beat',
                    destination='filter_cutoff',
                    waveform='saw_up',
                    filter_cutoff_depth=0.55,
                ),
                waveshaper=dict(drive=2.3, contour=0.0, level=0.74),
            ),
        ),
    ]

    for name, _, patch in patch_specs:
        save(SOURCE / 'patches' / f'{name}.json', patch)

    drum_specs = {
        'meteor_kick': ('maxwell', 36, 0.72, 0.08, 0.12),
        'meteor_snare': ('maxwell', 37, 0.52, 0.07, 0.10),
        'orbit_hat': ('chiptune', 40, 0.24, 0.04, 0.05),
    }

    specifications = [
        ('grit_bass', 0, True),
        ('orbital_riff', 1, True),
        ('lead_answer', 2, True),
        ('meteor_kick', 0, False),
        ('meteor_snare', 0, False),
        ('orbit_hat', 0, False),
        ('dry_shot', 47, True),
        ('heavy_rock', 58, True),
        ('middle_rock', 57, True),
        ('bright_rock', 56, True),
        ('ship_crash', 55, True),
    ]
    instruments = []
    for name, program, pitched in specifications:
        if pitched:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='synth', patch=f'patches/{name}.json'),
                    midi_program=program,
                    gain=1.0,
                    pan=0.0,
                )
            )
        else:
            kit_name, base_note, gain, _, _ = drum_specs[name]
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit=kit_name, base_note=base_note),
                    midi_program=program,
                    gain=gain,
                    pan=0.0,
                )
            )

    tracks=[dict(name=name,instrument=instrument,notes=[]) for name,instrument in
            [('EngineRoom',0),('OrbitRiff',1),('CometAnswer',2),('Kick',3),('Snare',4),('Hat',5),
             ('theme',7),('drum',6),('surge',7),('crash',10),('fanfare',9),('life',9),('jam',9)]]
    # A three-plus-two rock phrase: clipped repeated fifths followed by a falling answer.
    hooks=[
        [(0,66,160),(360,73,100),(600,73,100),(960,69,240),(1440,76,160),(1800,73,100),(2160,66,240)],
        [(0,69,160),(360,66,100),(720,73,160),(1200,76,160),(1680,73,160),(2160,69,240)],
        [(0,73,160),(360,76,100),(600,73,100),(960,69,240),(1440,66,160),(1920,64,160)],
        [(0,66,360),(720,69,120),(1080,73,120),(1440,76,360),(2160,73,240)],
        [(0,78,160),(360,81,100),(600,85,100),(960,88,240),(1440,85,160),(1800,81,100),(2160,78,240)],
        [(0,85,160),(360,81,100),(720,78,160),(1200,76,160),(1680,73,160),(2160,76,240)],
        [(0,88,160),(360,85,100),(600,81,100),(960,78,240),(1440,76,160),(1920,73,160)],
        [(0,81,360),(720,78,120),(1080,76,120),(1440,73,360),(2160,66,240)],
    ]
    for bar in range(32):
        start=bar*2400
        reduced=16<=bar<24
        for offset,key in [(0,30),(360,42),(720,37),(960,30),(1440,40),(1800,37),(2160,33)]:
            if not reduced or offset in (0,1440):
                tracks[0]['notes'].append(note(key,start+offset,130,114 if offset in (0,1440) else 94))
        if not reduced or bar%2==0:
            for offset,key,length in hooks[bar%4+(4 if 8<=bar<16 else 0)]:
                tracks[1]['notes'].append(note(key,start+offset,length,94 if bar>=24 else 83))
        if bar%2==1:
            for offset,key in [(1560,85),(1920,81),(2160,78)]:
                tracks[2]['notes'].append(note(key,start+offset,150,87))
        for offset in ([0,1440] if reduced else [0,720,1440,1920]):
            tracks[3]['notes'].append(note(36,start+offset,90,118))
        for offset in [480,1680]:
            tracks[4]['notes'].append(note(38,start+offset,80,112))
        for offset in range(0,2400,480 if reduced else 240):
            tracks[5]['notes'].append(note(42,start+offset,35,77 if offset%480 else 48))
        if bar%8==7:
            for offset in [1920,2040,2160,2280]:
                tracks[4]['notes'].append(note(38,start+offset,65,88+(offset-1920)//15))
    tracks[0]['notes'].append(note(30,76680,120,114))
    for index,key in enumerate([66,73,69,76,73,66]*4):
        tracks[6]['notes'].append(note(key,index*240,130,118))
    # Continuous short gates preserve positional shots, including the loop seam.
    for tick in range(0,76800,120):
        tracks[7]['notes'].append(note([54,61,57,64,61][(tick//480)%5],tick,120,64))
    tracks[8]['notes'].append(note(42,0,65,48))
    for key in [42,49]:
        tracks[9]['notes'].append(note(key,0,400,122))
    for key in [78,81,85]:
        tracks[10]['notes'].append(note(key,0,400,122))
    tracks[11]['notes'].append(note(90,0,240,124))
    for index,key in enumerate([66,69,73,64]):
        tracks[12]['notes'].append(note(key,index*240,90,76))
    project=dict(format='midi-evil-project',version=2,name='Meteor Sizzle',tempo_bpm=160,
                 beats_per_bar=5,beat_unit=4,ticks_per_quarter=480,sample_rate=32000,
                 master_gain=0.8,instruments=instruments,tracks=tracks)
    (SOURCE/'meteor_sizzle.evil').write_text(json.dumps(project,separators=(',',':'))+'\n')
    presets,renders=[],[]
    for index,(name,program,pitched) in enumerate(specifications):
        keys={entry['pitch'] for track in tracks if track['instrument']==index for entry in track['notes']}
        if index in (8,9):
            keys.update(entry['pitch'] for entry in tracks[6]['notes'])
        zones=[]
        for key in sorted(keys):
            filename=f'rendered/{name}_{key}.wav'
            renders.append(dict(instrument=index,key=key,ticks=720,wav=filename))
            if pitched:
                longest_note_seconds = 0.42
                release_seconds = 0.05
            else:
                _, _, _, longest_note_seconds, release_seconds = drum_specs[name]
            zones.append(dict(wav=filename,keys=[key,key],root=key,
                              release_seconds=release_seconds,
                              longest_note_seconds=longest_note_seconds))
        if pitched:
            presets.append(dict(name=name,bank=0,program=program,zones=zones))
        else:
            percussion=next((preset for preset in presets if preset['bank']==128),None)
            if percussion is None:
                percussion=dict(name='Meteor drums',bank=128,program=0,zones=[])
                presets.append(percussion)
            percussion['zones'].extend(zones)
    save(SOURCE/'bank.json',dict(version=1,name='Meteor Sizzle',copyright='Original AI synthesis; Be Insiculous; CC0-1.0',presets=presets))
    save(SOURCE/'render.json',dict(seed=11800,sample_rate=32000,velocity=127,gain=0.8,
                                  backing_pitch_classes=[1,4,6,9],cue_pitch_classes=[1,4,6,9],renders=renders))


if __name__=='__main__':
    main()
