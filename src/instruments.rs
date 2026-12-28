//! The instrument library. Scores can name these, e.g. `"instrument": "piano"`,
//! and reshape any of them with modifiers, e.g. `"dark.wide.piano"`.

use crate::score::{Body, Drum, Filter, Instrument, Wave};
use crate::spec;

/// Family, name and sound. See [`crate::spec`] for the format.
#[rustfmt::skip]
const LIBRARY: &[(&str, &[(&str, &str)])] = &[
    ("keys", &[
        ("piano", "piano k=3.2,.35 bright=.55"),
        ("grand_piano", "piano k=4.5,.5 bright=.65 send=1.2"),
        ("felt_piano", "piano k=2.8,.6 bright=.2 lp=1800 send=1.3"),
        ("upright_piano", "piano k=2.2,.3 bright=.45 cho=.15"),
        ("honky_tonk", "piano k=2.0,.25 bright=.75 cho=.8"),
        ("toy_piano", "chime k=.9,.3 bright=.8"),
        ("epiano", "sine fm=1,1.6,1.2 cho=.45 trem=4.2,.18 e=.004,2.2,.15,.3"),
        ("suitcase_piano", "sine fm=1,1.1,2 cho=.7 trem=5.5,.4 e=.005,2.8,.12,.4"),
        ("wurlitzer", "sine fm=2,.9,.8 trem=5.8,.3 dr=1.4 e=.004,1.6,.2,.2"),
        ("dx_piano", "sine fm=14,.8,.4 cho=.4 e=.002,2.4,.1,.3 oct=12,.15"),
        ("clavinet", "square duty=.18 lp=2400,2,2.2,.12 e=.002,.5,.1,.06"),
        ("harpsichord", "pluck k=1.4,.08 bright=1 oct=12,.45 hp=200"),
        ("celesta", "glass k=1.6,.8 bright=.35 send=1.3"),
        ("synth_keys", "tri u=3,8,.6 fm=2,.5,.6 e=.004,1,.3,.25"),
    ]),
    ("organ", &[
        ("organ", "organ k=1,.08 bright=.5 cho=.6"),
        ("drawbar_organ", "drawbar k=1,.06 bright=.7 cho=.8 trem=6.2,.2"),
        ("rock_organ", "drawbar k=1,.06 bright=.8 amp=.35 cho=.7"),
        ("church_organ", "organ k=1,.6 bright=.8 oct=12,.6 send=1.8"),
        ("pipe_flutes", "tube k=30,.3 bright=.5 send=1.6"),
        ("reed_organ", "square duty=.35 lp=2000 e=.08,.2,.9,.2 vib=4,.05 u=2,7"),
        ("accordion", "square duty=.3 u=3,16,.5 lp=3200 e=.05,.1,.9,.1 trem=5,.12"),
        ("harmonica", "square duty=.2 bp=1600,.8 e=.03,.1,.85,.08 vib=5.5,.2,.25 breath=.05"),
        ("melodica", "square duty=.42 lp=2600 e=.03,.1,.85,.1 breath=.06 vib=5,.08,.4"),
        ("synth_organ", "sine u=3,5 oct=12,.6 e=.01,.05,1,.08 cho=.5"),
    ]),
    ("guitar", &[
        ("guitar", "pluck k=2.2,.25 bright=.35"),
        ("steel_guitar", "pluck k=3,.3 bright=.8 cho=.25"),
        ("nylon_guitar", "pluck k=1.8,.2 bright=.18 lp=2600"),
        ("twelve_string", "pluck k=3,.3 bright=.85 oct=12,.55 cho=.6"),
        ("jazz_guitar", "pluck k=1.8,.15 bright=.2 lp=1400 sub=.15"),
        ("clean_guitar", "pluck k=2.8,.2 bright=.6 cho=.3 amp=.12"),
        ("chorus_guitar", "pluck k=3.2,.3 bright=.6 cho=1 send=1.3"),
        ("muted_guitar", "pluck k=.22,.03 bright=.4 lp=1800"),
        ("funk_guitar", "pluck k=.35,.03 bright=.85 hp=350"),
        ("crunch_guitar", "pluck k=3.5,.15 bright=.7 amp=.45"),
        ("overdrive_guitar", "pluck k=4,.2 bright=.75 amp=.65 vib=5.5,.15,.35"),
        ("distortion_guitar", "saw u=2,7,.5 lp=3600 e=.002,3,.55,.1 amp=.8"),
        ("metal_guitar", "saw u=3,9,.8 oct=-12,.45 lp=4200 e=.001,2,.6,.05 amp=.9 send=.4"),
        ("palm_mute", "saw u=2,8 oct=-12,.5 lp=700,.9,2.2,.07 e=.001,.16,.1,.03 amp=.85 send=.25"),
        ("lead_guitar", "saw lp=2800,1.2 e=.008,.4,.75,.2 vib=5.8,.3,.25 amp=.75 send=1.2"),
        ("fuzz_guitar", "square fold=.25 lp=2600 e=.004,1,.6,.12 amp=.95"),
        ("slide_guitar", "pluck k=3.5,.4 bright=.7 vib=5,.45,.2 amp=.2"),
        ("surf_guitar", "pluck k=2.4,.3 bright=.85 trem=7,.55 amp=.15 send=1.7"),
        ("harmonics", "sine oct=19,.3 e=.002,2,0,.4 send=1.4"),
        ("baritone_guitar", "pluck k=3,.3 bright=.5 oct=-12,.6 amp=.2"),
        ("ukulele", "pluck k=.9,.12 bright=.45 hp=250"),
        ("banjo", "pluck k=.7,.08 bright=1 hp=400 oct=12,.25"),
        ("mandolin", "pluck k=1,.1 bright=.85 cho=.5 oct=12,.3 trem=11,.35"),
        ("dobro", "pluck k=2,.2 bright=.9 bp=1400,.7"),
    ]),
    ("bass", &[
        ("synth_bass", "saw sub=.45 dr=1.5 send=.1 lp=420,1.4,2.4,.18 e=.003,.2,.6,.07"),
        ("sub_bass", "sine send=.05 dr=1.2 e=.02,.2,.85,.15"),
        ("upright_bass", "pluck k=1.6,.12 bright=.25 sub=.35 send=.25 lp=900"),
        ("chip_bass", "tri send=.1 e=.002,.1,.8,.04"),
        ("finger_bass", "pluck k=2,.1 bright=.35 sub=.4 lp=1400 send=.1"),
        ("pick_bass", "pluck k=1.8,.08 bright=.8 sub=.3 lp=2600 send=.1"),
        ("slap_bass", "pluck k=1.1,.06 bright=1 sub=.3 lp=900,1.5,3,.08 send=.1"),
        ("fretless_bass", "tri sub=.3 lp=800,1,1,.3 e=.02,.3,.7,.12 vib=4.5,.15,.25 send=.2"),
        ("muted_bass", "pluck k=.25,.03 bright=.2 sub=.5 lp=700"),
        ("rock_bass", "saw sub=.4 lp=1200,.9,1.2,.1 e=.002,.5,.6,.05 amp=.4 send=.1"),
        ("metal_bass", "saw oct=-12,.6 lp=1600 e=.001,.4,.65,.04 amp=.7 send=.05"),
        ("fuzz_bass", "square sub=.5 fold=.2 lp=900,1.4,1.5,.2 e=.002,.4,.7,.06 amp=.5 send=.1"),
        ("reese_bass", "saw u=3,28,.3 lp=650,1.6 lfo=.35,.9 sub=.4 dr=2 e=.01,.3,.85,.1 send=.1"),
        ("wobble_bass", "saw u=2,14 lp=500,4 lfo=3.5,2.4 sub=.5 dr=3 e=.005,.2,.9,.08 send=.1"),
        ("growl_bass", "saw fm=.5,3 fold=.35 lp=900,3 lfo=5,1.6 sub=.4 dr=2.5 e=.005,.2,.8,.06 send=.1"),
        ("neuro_bass", "square u=3,30,.6 ring=.5 fold=.3 bp=700,2.5 lfo=2.2,1.8 sub=.6 e=.005,.3,.9,.05 send=.1"),
        ("808_bass", "sine sl=-.4 dr=2.2 e=.002,1.8,0,.12 send=.02"),
        ("808_distorted", "sine dr=8 lp=1800 e=.002,1.6,0,.1 send=.02"),
        ("acid_bass", "saw lp=280,9,3.6,.16 dr=2 e=.002,.25,.35,.05 send=.15"),
        ("square_bass", "square duty=.5 lp=900,1,1.5,.15 sub=.3 e=.003,.2,.6,.05 send=.1"),
        ("pulse_bass", "square duty=.2 lp=1500,1.4,1.8,.12 e=.002,.18,.45,.04 send=.1"),
        ("fm_bass", "sine fm=1,3.5,.25 sub=.3 e=.002,.5,.4,.06 send=.1"),
        ("rubber_bass", "tri fm=.5,1.8,.15 sl=-.2 e=.004,.35,.2,.08 send=.15"),
        ("moog_bass", "saw u=2,9,.2 oct=-12,.5 lp=380,2,2.8,.22 dr=1.6 e=.004,.3,.55,.09 send=.1"),
        ("donk_bass", "sine fm=2,5,.05 dr=2 e=.001,.14,0,.02 send=.1"),
        ("tuba_bass", "saw lp=520,.8,.8,.15 e=.05,.2,.75,.1 send=.5"),
        ("bowed_bass", "saw u=3,6,.3 lp=900 e=.14,.3,.85,.2 vib=5,.08,.4 breath=.03 send=.8"),
        ("synth_sub", "sine oct=12,.25 e=.008,.15,.9,.09 dr=1.4 send=.02"),
    ]),
    ("strings", &[
        ("strings", "saw u=5,9,.8 vib=5.4,.1,.5 cho=.3 send=1.3 lp=3200,.7,-.8,.5 e=.28,.4,.85,.45"),
        ("violin", "saw u=2,4,.2 vib=5.8,.22,.25 lp=4200,.9 breath=.04 e=.1,.2,.85,.18 send=1.2"),
        ("viola", "saw u=2,4,.2 vib=5.4,.2,.3 lp=2800,.9 breath=.04 e=.13,.2,.85,.2 send=1.2"),
        ("cello", "saw u=2,5,.2 vib=5,.18,.35 lp=1900,1 sub=.15 e=.14,.3,.85,.25 send=1.2"),
        ("contrabass", "saw u=3,6,.3 lp=1000 sub=.2 e=.2,.3,.85,.3"),
        ("violins", "saw u=7,13,.9 vib=5.6,.12,.3 cho=.35 lp=4600 e=.22,.4,.85,.4 send=1.4"),
        ("cellos", "saw u=6,11,.7 vib=5,.1,.4 cho=.25 lp=2200 e=.2,.4,.85,.4 send=1.3"),
        ("slow_strings", "saw u=7,12,.95 cho=.5 lp=2600 e=1.2,.8,.85,1.8 send=1.5"),
        ("spiccato", "saw u=5,10,.7 lp=3400,.8,1,.08 e=.015,.18,0,.08 send=1.3"),
        ("staccato_strings", "saw u=6,11,.8 lp=3000 e=.02,.25,.35,.08 send=1.3"),
        ("tremolo_strings", "saw u=6,12,.9 lp=3200 trem=13,.65 e=.1,.3,.85,.3 send=1.4"),
        ("pizzicato", "pluck k=.45,.15 bright=.3"),
        ("synth_strings", "saw u=4,18,1 cho=.8 lp=3800 e=.18,.3,.8,.5 oct=12,.25"),
        ("octave_strings", "saw u=5,10,.9 oct=-12,.7 lp=3000 e=.16,.3,.85,.35 send=1.4"),
        ("fiddle", "saw lp=3600,1.4 vib=6.2,.3,.15 breath=.08 e=.04,.15,.8,.1"),
    ]),
    ("brass", &[
        ("brass", "saw u=3,8,.5 vib=5.2,.12,.35 lp=1500,.8,1.4,.35 dr=1.3 e=.06,.2,.8,.18"),
        ("trumpet", "saw lp=2600,1.1,1.6,.2 dr=1.4 vib=5.4,.16,.3 e=.035,.15,.8,.12"),
        ("muted_trumpet", "square duty=.22 bp=1700,1.6 e=.03,.1,.8,.1 vib=5.5,.15,.3"),
        ("trombone", "saw lp=1100,.9,1.4,.3 dr=1.4 e=.07,.2,.8,.16 vib=4.6,.1,.4"),
        ("french_horn", "saw u=2,6,.3 lp=900,.8,.9,.4 e=.11,.3,.8,.3 send=1.6"),
        ("tuba", "saw lp=480,.8,1,.25 sub=.3 e=.07,.2,.8,.14"),
        ("flugelhorn", "tri fm=1,1.1,.5 lp=1800 e=.06,.2,.8,.18 vib=5,.14,.35"),
        ("brass_section", "saw u=6,13,.8 lp=2200,.8,1.6,.25 dr=1.6 e=.04,.2,.8,.16 send=1.3"),
        ("epic_brass", "saw u=7,14,.9 oct=-12,.65 lp=1700,.9,1.9,.45 dr=2 e=.08,.4,.85,.35 send=1.5"),
        ("brass_stab", "saw u=5,16,.9 lp=900,1.2,3,.12 dr=1.8 e=.005,.3,.2,.12 send=1.3"),
        ("braam", "saw u=7,24,.8 oct=-12,.9 lp=420,1.4,2.8,1.1 amp=.55 e=.05,2.5,.5,1.2 send=1.7"),
        ("synth_brass", "saw u=3,12 lp=700,1.3,2.8,.28 e=.02,.3,.6,.15 cho=.3"),
        ("sax_stab", "saw u=4,14 lp=1800,1.4,1.2,.1 dr=1.8 e=.01,.2,.1,.08"),
    ]),
    ("woodwind", &[
        ("flute", "tri breath=.22 vib=5,.18,.4 send=1.2 lp=4200 e=.07,.15,.85,.16"),
        ("piccolo", "tri breath=.12 vib=6,.14,.25 oct=12,.35 e=.035,.1,.85,.1 send=1.2"),
        ("alto_flute", "tri breath=.4 vib=4.6,.18,.45 lp=2400 e=.11,.2,.8,.25 send=1.4"),
        ("pan_flute", "sine breath=.55 e=.05,.3,.6,.2 vib=4.8,.2,.3 send=1.5"),
        ("shakuhachi", "tri breath=.65 vib=4,.45,.3 sl=.3 e=.09,.4,.7,.3 send=1.6"),
        ("ocarina", "sine breath=.08 vib=4.8,.12,.3 e=.04,.1,.9,.12"),
        ("recorder", "tri breath=.1 lp=3200 e=.03,.1,.9,.08"),
        ("tin_whistle", "sine breath=.18 oct=12,.25 vib=5.8,.2,.2 e=.025,.1,.85,.08"),
        ("clarinet", "square breath=.06 vib=4.8,.08,.5 lp=2200,.8,.4,.2 e=.05,.1,.85,.12"),
        ("bass_clarinet", "square lp=900,.9,.5,.2 sub=.2 breath=.08 e=.06,.15,.85,.15"),
        ("oboe", "square duty=.16 bp=1500,.9 vib=5.6,.14,.3 e=.045,.1,.85,.1"),
        ("english_horn", "square duty=.2 bp=1000,.9 vib=5,.14,.35 e=.06,.15,.85,.14"),
        ("bassoon", "square duty=.24 lp=950,1.4 breath=.05 vib=4.8,.1,.4 e=.05,.15,.85,.12"),
        ("soprano_sax", "saw bp=1900,.7 breath=.12 vib=5.5,.2,.3 dr=1.5 e=.04,.15,.85,.12"),
        ("alto_sax", "saw lp=2400,1.3,.8,.2 breath=.14 vib=5.2,.22,.3 dr=1.6 e=.045,.2,.8,.14"),
        ("tenor_sax", "saw lp=1700,1.4,.8,.2 breath=.2 vib=4.8,.24,.35 dr=1.8 e=.05,.2,.8,.16"),
        ("bari_sax", "saw lp=1100,1.3,.9,.2 breath=.18 dr=2 sub=.15 e=.05,.2,.8,.14"),
        ("bagpipe", "saw oct=-12,.5 bp=1500,1 u=2,9 dr=2 e=.03,.05,1,.06"),
    ]),
    ("lead", &[
        ("lead", "saw u=3,10,.4 vib=5.5,.18,.3 lp=2800,1.2,1.2,.3 e=.008,.2,.65,.18"),
        ("supersaw", "saw u=7,14,.9 cho=.2 lp=5200,.8,.8,.4 e=.01,.3,.7,.25"),
        ("saw_lead", "saw e=.005,.15,.75,.12 lp=4500,.9 vib=5.5,.14,.35"),
        ("square_lead", "square duty=.5 lp=3200,.9 e=.005,.15,.7,.12 vib=5.5,.16,.3"),
        ("pulse_lead", "square duty=.18 u=2,9,.4 lp=4200 e=.004,.2,.65,.12"),
        ("sine_lead", "sine vib=5.6,.25,.2 e=.02,.1,.9,.15 sl=0 send=1.3"),
        ("triangle_lead", "tri vib=5.4,.18,.25 e=.01,.1,.85,.12"),
        ("hard_lead", "saw u=5,18,.6 oct=12,.35 dr=4 lp=4800,1.2 e=.002,.2,.7,.08"),
        ("sync_lead", "saw fm=1,2.4,.5 fold=.2 lp=3800,1.5,1,.25 e=.004,.2,.7,.12"),
        ("acid_lead", "saw lp=600,11,3.2,.18 dr=2.5 e=.002,.3,.4,.07"),
        ("fm_lead", "sine fm=2,2.2,.8 vib=5.5,.15,.3 e=.006,.2,.7,.15"),
        ("ring_lead", "tri ring=1.41 lp=3600 e=.005,.3,.6,.15"),
        ("fifth_lead", "saw u=3,9 oct=7,.65 lp=3000,1,1,.3 e=.006,.2,.65,.15"),
        ("octave_lead", "square duty=.35 oct=-12,.6 lp=3400 e=.004,.15,.7,.1"),
        ("theremin", "sine vib=6,.5,.15 e=.15,.2,.95,.3 send=1.5 oct=12,.06"),
        ("whistle_lead", "sine breath=.06 vib=5.5,.3,.25 oct=12,.12 e=.06,.1,.9,.14"),
        ("trance_lead", "saw u=7,22,1 oct=12,.4 lp=6000,.8,.5,.3 e=.006,.3,.65,.3 send=1.3"),
        ("hoover", "saw u=7,45,.9 sl=-.8 oct=-12,.6 cho=.8 lp=2600 dr=2.5 e=.03,.3,.75,.2"),
        ("scream_lead", "saw fold=.5 bp=1900,2.4 vib=6.5,.4,.2 dr=3 e=.005,.2,.8,.12"),
        ("talk_lead", "saw u=3,14 vowel=a e=.01,.2,.8,.12 vib=5,.15,.3"),
    ]),
    ("pad", &[
        ("warm_pad", "saw u=5,13,.95 sub=.2 cho=.4 send=1.3 lp=1100 lfo=.11,.45 e=.9,.6,.8,1.6"),
        ("choir_pad", "saw u=5,11,.9 vib=4.8,.14 breath=.12 cho=.5 send=1.5 bp=850,1.1 e=.6,.5,.9,1.2"),
        ("glass_pad", "sine fm=2,.8 u=3,8 cho=.5 send=1.5 e=.8,1,.7,2"),
        ("dark_pad", "saw u=5,15,.9 sub=.35 lp=420,1.1 lfo=.07,.6 e=1.4,.8,.85,2.4 send=1.4"),
        ("bright_pad", "saw u=7,16,1 oct=12,.35 lp=5200 e=.7,.6,.8,1.6 cho=.5 send=1.4"),
        ("sweep_pad", "saw u=5,12,.9 lp=300,3 sweep=4 e=1.2,.5,.9,1.8 send=1.4"),
        ("motion_pad", "square u=3,14,1 lp=900,2.2 lfo=.6,1.3 e=.5,.5,.8,1.4 cho=.6 send=1.3"),
        ("air_pad", "tri breath=.5 u=3,9 oct=12,.3 e=1,1,.75,2.2 send=1.7"),
        ("space_pad", "sine fm=3,.6 oct=19,.3 cho=.8 trem=.4,.4 e=1.8,1,.8,3 send=1.9"),
        ("analog_pad", "saw u=3,16,.8 oct=-12,.4 lp=1500,.9 lfo=.2,.3 cho=.7 e=.5,.8,.8,1.4"),
        ("pwm_pad", "square duty=.3 u=6,13,1 lp=2000 cho=.8 e=.6,.6,.85,1.5 send=1.3"),
        ("shimmer_pad", "tri u=5,10,1 oct=12,.6 trem=5,.2 cho=.7 e=1.1,.8,.8,2.5 send=2"),
        ("drone_pad", "saw u=7,9,.9 sub=.5 lp=600,1.5 lfo=.05,1 e=2.5,1,.9,3 send=1.5"),
        ("metal_pad", "saw ring=2.76 lp=2200 u=3,12 e=1,1,.7,2.5 send=1.7"),
        ("ghost_pad", "sine vib=3,.35 breath=.3 fm=1.01,1.2 e=1.5,1,.8,2.5 send=1.9"),
        ("vowel_pad", "saw u=5,12,.9 vowel=o e=.8,.6,.85,1.6 send=1.5"),
    ]),
    ("synth", &[
        ("pluck_synth", "saw u=3,9 lp=700,2,3.2,.22 e=.002,.35,0,.12"),
        ("trance_pluck", "saw u=5,18,1 lp=900,1.4,3.4,.14 e=.001,.28,0,.14 send=1.4"),
        ("soft_pluck", "tri u=2,7 lp=1400,.8,1.6,.18 e=.003,.5,0,.2"),
        ("square_pluck", "square duty=.3 lp=800,2.4,3,.12 e=.001,.22,0,.08"),
        ("fm_pluck", "sine fm=3,3,.15 e=.001,.4,0,.14"),
        ("house_stab", "saw u=4,20,.9 oct=7,.5 lp=1400,1.6,1.8,.1 e=.004,.22,.15,.1 send=1.3"),
        ("rave_stab", "saw u=7,30,1 oct=-12,.7 lp=3000,1,1.5,.2 dr=2.5 e=.002,.35,.2,.15"),
        ("chord_stab", "square u=3,12 lp=1800,1.2,1.5,.09 e=.002,.18,.1,.08"),
        ("trance_gate", "saw u=7,16,1 lp=4200 trem=8.533,1 e=.01,.2,.9,.15 send=1.3"),
        ("vapor_keys", "square duty=.45 u=3,22,.9 lp=1300 cho=1 e=.02,1.2,.3,.5 send=1.6"),
        ("synth_bell", "sine fm=3.5,2,1.6 e=.001,2.2,0,.8 send=1.4"),
        ("digital_keys", "tri fm=7,1.2,.3 e=.002,.9,.15,.2 cho=.4"),
        ("glitch_synth", "square crush=5 fm=5.3,2.2,.1 e=.001,.09,.2,.02"),
        ("bit_synth", "saw crush=4 lp=3000 e=.002,.2,.6,.05"),
        ("laser_synth", "saw sl=-12 lp=3600,3 e=.001,.3,0,.05"),
        ("wavefold_synth", "sine fold=.7 e=.004,.6,.4,.2 vib=4,.08"),
    ]),
    ("mallet", &[
        ("marimba", "marimba k=1.1,.5 bright=.5"),
        ("vibraphone", "vibraphone k=3.5,.6 bright=.45 trem=5.2,.3"),
        ("xylophone", "bar k=.45,.25 bright=.75"),
        ("glockenspiel", "glass k=1.8,.9 bright=.65 send=1.3"),
        ("kalimba", "kalimba k=1.6,.6 bright=.5"),
        ("music_box", "kalimba k=2.4,1 bright=.8 send=1.3"),
        ("balafon", "wood k=.55,.3 bright=.6"),
        ("wood_block", "wood k=.12,.08 bright=.7"),
        ("steelpan", "steelpan k=1.2,.5 bright=.7"),
        ("handpan", "steelpan k=3.2,1.2 bright=.35 lp=3000 send=1.4"),
        ("tongue_drum", "tube k=2.4,.9 bright=.3 send=1.4"),
        ("crotales", "chime k=2.5,1.4 bright=.7 oct=12,.3 send=1.5"),
    ]),
    ("bell", &[
        ("bell", "bell k=4,2 bright=.55 send=1.4"),
        ("church_bell", "bell k=8,4 bright=.45 oct=-12,.5 send=1.8"),
        ("tubular_bells", "chime k=5,2.5 bright=.55 send=1.6"),
        ("hand_bell", "chime k=2,1 bright=.75"),
        ("singing_bowl", "bowl k=9,5 bright=.5 send=1.7"),
        ("wind_chime", "glass k=3,2 bright=.8 oct=7,.3 send=1.8"),
        ("crystal", "glass k=2.6,1.6 bright=.5 oct=12,.35 cho=.5 send=1.8"),
        ("gamelan", "metal k=2.2,1.2 bright=.4 send=1.4"),
        ("anvil_bell", "metal k=1,.4 bright=.9"),
        ("temple_bell", "bowl k=12,6 bright=.4 oct=-12,.6 send=1.6"),
    ]),
    ("world", &[
        ("harp", "pluck k=3,1.2 bright=.5 send=1.3"),
        ("celtic_harp", "pluck k=2.2,.9 bright=.75 send=1.4"),
        ("lute", "pluck k=1.3,.2 bright=.5 bp=1200,.6"),
        ("sitar", "pluck k=3,.4 bright=1 ring=2.01 vib=4,.25,.1 bp=2200,.8 oct=12,.3"),
        ("tanpura", "pluck k=6,2 bright=.9 cho=.9 send=1.3 oct=7,.35"),
        ("veena", "pluck k=2.5,.4 bright=.6 vib=5,.55,.2 sub=.2"),
        ("shamisen", "pluck k=.55,.08 bright=1 bp=1800,.9"),
        ("koto", "pluck k=2,.3 bright=.85 hp=200 send=1.3"),
        ("guzheng", "pluck k=2.8,.5 bright=.75 vib=5.5,.3,.25 send=1.4"),
        ("pipa", "pluck k=1,.1 bright=.95 trem=13,.55"),
        ("erhu", "saw bp=1300,1.3 vib=5.8,.45,.2 breath=.07 e=.09,.2,.85,.18 sl=.2"),
        ("morin_khuur", "saw u=2,7 lp=1400,2 vib=5,.3,.3 breath=.12 e=.14,.3,.85,.25"),
        ("duduk", "square duty=.3 lp=1100,1.8 vib=4.6,.35,.35 breath=.2 e=.14,.3,.85,.3 send=1.5"),
        ("zurna", "square duty=.14 bp=2100,1.2 vib=6.5,.35,.1 dr=2 e=.02,.1,.85,.08"),
        ("didgeridoo", "saw vowel=o lfo=2.4,.8 lp=700,3 sub=.4 breath=.1 e=.2,.3,.9,.3"),
        ("jaw_harp", "square duty=.2 bp=900,7 lfo=6,1.4 e=.004,.8,.2,.1"),
        ("oud", "pluck k=1.6,.2 bright=.45 oct=12,.2 sub=.2"),
        ("bouzouki", "pluck k=1.4,.15 bright=.9 cho=.6 oct=12,.35"),
        ("santur", "pluck k=1.8,.8 bright=1 oct=12,.5 send=1.4"),
        ("kora", "pluck k=1.7,.6 bright=.6 oct=12,.2"),
        ("charango", "pluck k=.8,.1 bright=.8 oct=12,.4 cho=.4"),
        ("balalaika", "pluck k=.8,.08 bright=.85 trem=12,.5"),
        ("dulcimer", "pluck k=2.4,1 bright=.8 cho=.5 send=1.3"),
        ("uilleann_pipes", "saw bp=1200,1.2 oct=-12,.35 vib=5.5,.25,.2 e=.05,.1,.9,.1"),
    ]),
    ("voice", &[
        ("choir", "saw u=6,13,.9 vib=5,.16,.3 vowel=a breath=.06 e=.35,.4,.9,.8 send=1.6"),
        ("choir_oh", "saw u=6,12,.9 vib=4.8,.14,.3 vowel=o e=.4,.4,.9,.9 send=1.6"),
        ("choir_oo", "saw u=5,11,.9 vib=4.6,.12,.3 vowel=u e=.45,.4,.9,1 send=1.7"),
        ("boys_choir", "saw u=4,8,.8 vib=5.4,.1,.3 vowel=e oct=12,.5 e=.3,.4,.9,.8 send=1.7"),
        ("monk_chant", "saw u=4,10,.7 vowel=o oct=-12,.8 lp=900 e=.3,.5,.9,.7 send=1.8"),
        ("soprano", "saw vowel=a vib=6,.35,.3 e=.12,.3,.9,.35 send=1.5"),
        ("alto_voice", "saw vowel=o vib=5.6,.3,.35 e=.12,.3,.9,.35 send=1.4"),
        ("vocal_chop", "saw u=3,10 vowel=e sl=-.3 e=.008,.25,.2,.08 send=1.4"),
        ("battle_shout", "saw u=7,40,1 vowel=a nz=.3 oct=-12,.7 dr=3 sl=-2 e=.015,.45,.2,.18 send=1.3"),
        ("robot_voice", "square vowel=i ring=.25 e=.01,.2,.8,.08"),
    ]),
    ("chip", &[
        ("chip_lead", "square duty=.25 vib=6,.15,.2 send=.4 e=.002,.08,.6,.05"),
        ("chip_square", "square duty=.5 e=.001,.05,.7,.03 send=.3"),
        ("chip_thin", "square duty=.125 e=.001,.1,.5,.03 send=.3"),
        ("chip_triangle", "tri crush=5 e=.001,.05,.9,.02 send=.3"),
        ("chip_saw", "saw crush=4 e=.001,.1,.6,.03 send=.3"),
        ("chip_arp", "square duty=.25 e=.001,.07,.2,.02 send=.4"),
        ("chip_noise", "noise crush=3 e=.001,.08,0,.01 send=.2"),
        ("chip_bell", "square duty=.5 fm=3,1,.4 e=.001,.8,0,.2 send=.5"),
        ("game_organ", "square duty=.5 oct=12,.5 crush=6 e=.002,.05,.9,.04"),
        ("sid_lead", "square duty=.33 lp=2200,4,1.6,.3 vib=7,.25,.12 e=.002,.2,.6,.06"),
    ]),
    ("fx", &[
        ("riser", "saw u=7,30,1 nz=.35 lp=400,2 sweep=5 sl=12 e=2,.2,1,.15 send=1.5"),
        ("downer", "saw u=5,25,.9 lp=4000,1.5 sweep=-5 sl=-24 e=.01,2.5,0,.4 send=1.5"),
        ("noise_sweep", "noise bp=500,2.5 sweep=4 e=1.5,.3,.8,.4 send=1.4"),
        ("sub_drop", "sine sl=-30 dr=1.8 e=.005,1.8,0,.2 send=.2"),
        ("impact_hit", "saw u=7,60,1 oct=-12,.9 nz=.4 lp=1800,.8,2,.6 dr=4 e=.001,1.6,0,.6 send=1.8"),
        ("rumble", "brown lp=160 oct=-12,.6 e=.6,.5,.9,1.5"),
        ("static_noise", "noise crush=4 hp=1200 e=.01,.1,.8,.05"),
        ("orch_hit", "saw u=7,22,1 oct=12,.6 lp=3200,.8,1.5,.15 dr=2 e=.004,.45,0,.3 send=1.7"),
    ]),
];

/// Changes that can be put in front of any instrument name.
#[rustfmt::skip]
pub const MODIFIERS: &[(&str, &str)] = &[
    ("soft", "bright*.6 attack*3"),
    ("hard", "bright*1.4 dr+1.2 attack*.3"),
    ("bright", "bright*1.6 cutoff*2"),
    ("dark", "bright*.45 cutoff*.4"),
    ("muffled", "lp=700"),
    ("thin", "hp=700"),
    ("telephone", "bp=1500,1.2"),
    ("wide", "u=5,16,1 cho=.5"),
    ("detuned", "u=3,32,.8 cho=.7"),
    ("chorused", "cho=1"),
    ("tremolo", "trem=6,.6"),
    ("vibrato", "vib=5.5,.35,.2"),
    ("wobbly", "vib=3,.6 lfo=2,1.2"),
    ("short", "decay*.3 release*.4"),
    ("long", "decay*2.5 release*3"),
    ("swelling", "attack+.8 release+.8"),
    ("echoing", "send=2 release*2"),
    ("dry", "send=0"),
    ("distorted", "amp=.75"),
    ("crunchy", "amp=.4"),
    ("saturated", "dr+3"),
    ("folded", "fold=.45"),
    ("crushed", "crush=5"),
    ("lofi", "crush=8 lp=3200"),
    ("metallic", "ring=2.76"),
    ("robotic", "ring=.5"),
    ("breathy", "breath=.45"),
    ("noisy", "nz=.15"),
    ("octave_up", "oct=12,.7"),
    ("octave_down", "oct=-12,.8"),
    ("power", "oct=7,.8"),
    ("subby", "sub=.8"),
    ("sliding", "sl=-1"),
    ("singing", "vowel=a"),
    ("hollow", "vowel=o"),
    ("nasal", "vowel=i"),
];

fn base(wave: Wave, adsr: [f64; 4]) -> Instrument {
    let [attack, decay, sustain, release] = adsr;
    Instrument {
        wave,
        attack,
        decay,
        sustain,
        release,
        ..Instrument::default()
    }
}

/// A drum from the synthesized kit.
pub fn drum(kind: Drum, decay: f64, bright: f64) -> Instrument {
    Instrument {
        drum: kind,
        bright,
        send: match kind {
            Drum::Kick | Drum::Boom => 0.05,
            Drum::Hat | Drum::Shaker | Drum::OpenHat | Drum::Cabasa => 0.25,
            _ => 0.6,
        },
        ..base(Wave::Drum, [0.001, decay, 0.0, 0.02])
    }
}

/// Builds an instrument from a spec such as `"saw u=3,10 e=.01,.2,.7,.2"`.
pub(crate) fn from_spec(text: &str, roll: &mut dyn FnMut() -> f64) -> Instrument {
    let mut instrument = Instrument::default();
    for token in text.split_whitespace() {
        spec::apply(&mut instrument, token, roll);
    }
    instrument
}

/// Reshapes an instrument as one of the [`MODIFIERS`] describes.
fn modify(i: &mut Instrument, changes: &str) {
    for token in changes.split_whitespace() {
        let scaled = token.split_once('*');
        let added = token.split_once('+');
        if let Some((key, amount)) = scaled.or(added) {
            let amount: f64 = amount.parse().unwrap_or(1.0);
            let change = |v: f64| {
                if scaled.is_some() {
                    v * amount
                } else {
                    v + amount
                }
            };
            match key {
                "bright" => i.bright = change(i.bright).clamp(0.0, 1.0),
                "attack" => i.attack = change(i.attack).clamp(0.0, 30.0),
                "decay" => i.decay = change(i.decay).clamp(0.0, 30.0),
                "release" => i.release = change(i.release).clamp(0.0, 30.0),
                "dr" => i.drive = change(i.drive).clamp(1.0, 20.0),
                "cutoff" => {
                    let f = i.filter.get_or_insert_with(|| Filter {
                        cutoff: 6000.0,
                        ..Filter::default()
                    });
                    f.cutoff = change(f.cutoff).clamp(80.0, 16_000.0);
                }
                _ => {}
            }
        } else {
            spec::apply(i, token, &mut || 0.5);
        }
    }
}

/// An instrument by name, with any `modifier.` prefixes applied.
pub fn find(name: &str) -> Option<Instrument> {
    let mut parts = name.split('.').rev();
    let base = parts.next()?;
    let (family, _, text) = entries().find(|(_, n, _)| *n == base)?;
    let mut instrument = from_spec(text, &mut || 0.5);
    instrument.body = match (family, instrument.wave) {
        ("keys", Wave::Modal) if instrument.material == crate::score::Material::Piano => {
            Body::Piano
        }
        ("guitar", Wave::Pluck) => Body::Guitar,
        ("bass", Wave::Pluck) => Body::Bass,
        ("strings", Wave::Saw) if base != "synth_strings" => Body::Bow,
        ("brass", _) if base != "synth_brass" => Body::Brass,
        ("woodwind" | "world", Wave::Square) | ("woodwind", Wave::Saw) => Body::Reed,
        ("woodwind", _) => Body::Air,
        ("world" | "strings" | "keys", Wave::Pluck) | ("mallet", Wave::Modal) => Body::Wood,
        ("world", Wave::Saw) | ("bass", Wave::Saw)
            if matches!(base, "erhu" | "morin_khuur" | "bowed_bass") =>
        {
            Body::Bow
        }
        _ => Body::None,
    };
    // The nearest modifier applies first.
    for part in parts {
        let (_, changes) = MODIFIERS.iter().find(|(m, _)| *m == part)?;
        modify(&mut instrument, changes);
    }
    Some(instrument)
}

/// [`find`] for names known to exist.
pub(crate) fn get(name: &str) -> Instrument {
    find(name).unwrap_or_default()
}

/// Family, name and spec of everything in the library.
fn entries() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    LIBRARY
        .iter()
        .flat_map(|(family, list)| list.iter().map(move |(n, s)| (*family, *n, *s)))
}

/// The families, such as `"guitar"` or `"bass"`.
pub fn families() -> impl Iterator<Item = &'static str> {
    LIBRARY.iter().map(|(family, _)| *family)
}

/// The names in one family.
pub fn family(name: &str) -> impl Iterator<Item = &'static str> + '_ {
    entries()
        .filter(move |(f, _, _)| *f == name)
        .map(|(_, n, _)| n)
}

/// Every name in the library.
pub fn all_names() -> impl Iterator<Item = &'static str> {
    entries().map(|(_, n, _)| n)
}
