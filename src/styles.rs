//! The music styles, the drum grooves and the drum kits they are built from.
//!
//! A style spec starts from its family's and overrides what differs:
//! `t` tempo range, `modes` scales, `lead` `chords` `bass` `arp` instruments to
//! pick from, `comp` accompaniment figures, `line` bass figures, `beat` grooves,
//! `kit` drums, `prog` chord progressions (scale degrees from 0), `scale` melody
//! notes, `size` notes per chord, `swing`, `rev` room and mix, `echo`, `loud`.

use crate::score::Drum;

library! {
    /// A kind of music.
    Style {
        Cinematic "cinematic" "orchestral" "film movie orchestra score soundtrack"
            "t=72,104 modes=min,dor,maj,lyd lead=brass,strings,flute,piano,choir comp=sustain,pulse beat=trailer,march,halftime",
        Classical "classical" "orchestral" "baroque symphony sonata"
            "t=72,120 modes=maj,min lead=piano,flute,clarinet,violin,oboe chords=piano,strings,harp,harpsichord arp=piano,harp comp=broken,alberti,sustain prog=0.3.4.0|0.5.3.4|0.1.4.0 loud=-18",
        Orchestral "orchestral" "orchestral" "symphonic philharmonic"
            "lead=violins,french_horn,trumpet,oboe comp=sustain,ostinato arp=harp,pizzicato,celesta,piccolo",
        Trailer "trailer" "orchestral" "hollywood blockbuster"
            "t=82,104 modes=min,phr lead=epic_brass,braam,violins chords=cellos,choir bass=metal_bass,synth_bass,contrabass comp=ostinato,pulse beat=trailer kit=war line=eighths,long rev=.9,.34 loud=-13",
        Battle "battle" "orchestral" "combat war fight army siege"
            "t=132,164 modes=phrdom,min,phr,hung lead=epic_brass,violins,french_horn chords=staccato_strings,brass_section,choir bass=cellos,contrabass arp=spiccato comp=ostinato,gallop,pulse beat=war,march,gallop kit=war line=eighths,gallop loud=-13",
        Boss "boss" "orchestral" "bossfight villain showdown"
            "t=144,178 modes=hung,phrdom,dbl lead=scream_lead,epic_brass,violins,choir chords=choir,brass_stab,tremolo_strings bass=metal_bass,contrabass arp=spiccato,harpsichord comp=ostinato,gallop,riff beat=double,war,djent kit=war line=sixteenths,gallop,riff loud=-12",
        Adventure "adventure" "orchestral" "quest journey explore"
            "t=100,132 modes=maj,mix,dor lead=french_horn,trumpet,flute,fiddle comp=ostinato,pulse,strum beat=march,gallop,train",
        Fantasy "fantasy" "orchestral" "elven kingdom rpg"
            "t=80,108 modes=dor,lyd,min lead=flute,harp,violin,ocarina,soprano chords=strings,harp,choir_oh arp=harp,celtic_harp,celesta comp=broken,sustain beat=none",
        Heroic "heroic" "orchestral" "hero march"
            "t=96,124 modes=maj,mix lead=trumpet,french_horn,brass_section chords=strings,brass comp=ostinato,pulse beat=march kit=orch",
        Waltz "waltz" "orchestral" "ballroom"
            "t=130,180 modes=maj,min lead=violin,piano,clarinet,accordion chords=piano,strings bass=upright_bass,cello comp=waltz line=waltz beat=waltz kit=brush prog=0.4.4.0|0.3.4.0|0.5.1.4",
        Requiem "requiem" "orchestral" "lament funeral elegy"
            "t=50,70 modes=min,harm lead=cello,soprano,english_horn,violin chords=slow_strings,choir,church_organ comp=sustain,swell line=long rev=.95,.45",
        Sacred "sacred" "orchestral" "church hymn cathedral choir"
            "t=60,84 modes=maj,dor lead=soprano,church_organ,boys_choir chords=choir,church_organ,choir_oh bass=church_organ,contrabass comp=sustain line=long prog=0.3.0.4|0.3.4.0|0.5.3.4 rev=.97,.5",

        Metal "metal" "heavy" "heavymetal headbang heavy"
            "t=132,176",
        Thrash "thrash" "heavy" "speedmetal"
            "t=180,220 modes=phr,loc,min beat=punk,double,blast comp=riff,gallop line=sixteenths,gallop",
        Deathmetal "death-metal" "heavy" "brutal extreme growl"
            "t=180,230 modes=loc,phr,dbl lead=scream_lead,lead_guitar chords=distortion_guitar.octave_down bass=metal_bass beat=blast,double,breakdown line=sixteenths,riff",
        Doom "doom" "heavy" "sludge funeral-doom slow-metal"
            "t=54,76 modes=phr,loc,min lead=lead_guitar,monk_chant,cello chords=fuzz_guitar,distortion_guitar beat=halftime,breakdown comp=sustain,riff line=long,riff rev=.85,.3",
        Djent "djent" "heavy" "progressive-metal mathcore polyrhythm"
            "t=110,140 modes=phr,loc chords=palm_mute.dry,metal_guitar.octave_down beat=djent,breakdown,seven comp=riff line=riff",
        Metalcore "metalcore" "heavy" "hardcore-metal breakdown"
            "t=140,180 modes=min,phr,harm beat=breakdown,double,punk comp=riff,pulse line=riff,eighths",
        Powermetal "power-metal" "heavy" "dragon glory"
            "t=150,188 modes=harm,min,maj lead=lead_guitar,choir,french_horn chords=distortion_guitar,brass_section arp=harpsichord,spiccato beat=double,gallop comp=gallop,pulse line=gallop prog=0.5.6.0|0.6.5.6|0.3.4.4",
        Symphonicmetal "symphonic-metal" "heavy" "operatic gothic"
            "t=120,160 modes=harm,min,hung lead=soprano,violins,lead_guitar chords=distortion_guitar,choir,tremolo_strings arp=spiccato,church_organ beat=double,metal,war comp=pulse,gallop,ostinato",
        Industrial "industrial" "heavy" "factory machine cyberpunk-metal"
            "t=110,140 modes=phr,loc lead=scream_lead,hoover,robot_voice chords=distortion_guitar.robotic,rave_stab bass=neuro_bass,metal_bass,reese_bass kit=industrial beat=four,breakdown,breaks comp=riff,pulse line=sixteenths,riff",
        Numetal "nu-metal" "heavy" "rap-metal"
            "t=88,112 modes=phr,min beat=halftime,funk,boombap comp=riff line=riff,funk",
        Deathcore "deathcore" "heavy" "chugs slam"
            "t=100,150 modes=loc,dbl chords=palm_mute.octave_down bass=808_distorted,metal_bass beat=breakdown,blast,djent comp=riff line=riff",
        Aggrotech "aggrotech" "heavy" "ebm cyber-combat"
            "t=132,150 modes=phr,phrdom lead=hard_lead,hoover,talk_lead chords=rave_stab,supersaw.distorted bass=reese_bass,neuro_bass kit=industrial beat=four,dnb comp=gate,pulse line=sixteenths",

        Rock "rock" "rock" "band rocknroll"
            "t=108,140",
        Hardrock "hard-rock" "rock" "arena stadium"
            "t=100,132 chords=crunch_guitar,overdrive_guitar lead=lead_guitar,overdrive_guitar beat=rock,halftime comp=riff,pulse",
        Punk "punk" "rock" "skate rebel"
            "t=168,200 chords=distortion_guitar beat=punk comp=pulse line=eighths prog=0.3.4.3|0.4.5.3|0.3.0.4",
        Grunge "grunge" "rock" "garage-rock seattle"
            "t=92,124 modes=min,dor,phr chords=fuzz_guitar,distortion_guitar,chorus_guitar beat=rock,halftime comp=strum,sustain",
        Indie "indie" "rock" "alternative"
            "t=104,136 modes=maj,mix chords=clean_guitar,chorus_guitar,twelve_string lead=clean_guitar,synth_keys,glockenspiel comp=strum,broken,pulse",
        Surf "surf" "rock" "beach-rock"
            "t=140,172 modes=phrdom,maj,min chords=surf_guitar lead=surf_guitar beat=punk,rock comp=strum,tremolo line=walk,eighths",
        Psychedelic "psychedelic" "rock" "acid-rock trippy sixties"
            "t=88,120 modes=mix,dor,lyd lead=fuzz_guitar,sitar,theremin,rock_organ chords=rock_organ,chorus_guitar beat=rock,breaks comp=sustain,broken echo=.3",
        Postrock "post-rock" "rock" "crescendo shoegaze"
            "t=76,110 modes=maj,lyd,min lead=clean_guitar.echoing,lead_guitar.swelling chords=chorus_guitar,shimmer_pad comp=broken,tremolo,swell beat=rock,halftime rev=.9,.4",
        Rockabilly "rockabilly" "rock" "fifties rock-and-roll"
            "t=160,190 modes=maj,mix chords=clean_guitar bass=upright_bass,slap_bass beat=train comp=strum line=walk swing=.2 scale=blues prog=0.0.3.0|4.3.0.4",
        Ballad "ballad" "rock" "power-ballad anthem-slow"
            "t=64,84 chords=piano,clean_guitar lead=lead_guitar,piano,alto_voice beat=halftime comp=broken,sustain prog=0.4.5.3|5.3.0.4 rev=.7,.3",

        Electronic "electronic" "electronic" "edm dance club"
            "t=120,130",
        House "house" "electronic" "deep-house"
            "t=118,126 modes=min,dor beat=house chords=house_stab,epiano,organ comp=stab,skank line=offbeat,octaves size=4",
        Techno "techno" "electronic" "warehouse berlin"
            "t=128,142 modes=min,phr beat=techno lead=acid_lead,pluck_synth,ring_lead chords=chord_stab,dark_pad bass=moog_bass,acid_bass comp=stab line=sixteenths,offbeat,drone prog=0.0.0.0|0.0.6.0",
        Trance "trance" "electronic" "uplifting-trance rave-euphoria"
            "t=132,142 lead=trance_lead,supersaw chords=trance_gate,supersaw,analog_pad arp=trance_pluck beat=house comp=gate,sustain line=offbeat,eighths prog=5.3.0.4|0.5.2.6 rev=.75,.3",
        Acid "acid" "electronic" "303 squelch"
            "t=124,138 modes=min,phr lead=acid_lead bass=acid_bass chords=chord_stab,warm_pad beat=house,techno line=sixteenths,riff",
        Hardstyle "hardstyle" "electronic" "hard-dance raw"
            "t=148,156 modes=min,harm lead=hard_lead,hoover,supersaw chords=supersaw,rave_stab bass=808_distorted,donk_bass beat=hardstyle comp=pulse line=offbeat loud=-12",
        Hardcore "hardcore" "electronic" "gabber rave"
            "t=170,190 modes=min,phr lead=hoover,hard_lead chords=rave_stab bass=808_distorted beat=hardstyle,breaks comp=stab line=offbeat loud=-12",
        Dnb "dnb" "electronic" "drum-and-bass drumandbass liquid"
            "t=168,176 modes=min,dor beat=dnb bass=reese_bass,sub_bass,neuro_bass chords=warm_pad,epiano line=long,synco,riff",
        Jungle "jungle-breaks" "electronic" "breakbeat-jungle amen"
            "t=160,172 modes=min,dor beat=jungle bass=808_bass,sub_bass chords=vapor_keys,warm_pad line=synco,sub808 echo=.22",
        Dubstep "dubstep" "electronic" "wobble drop brostep"
            "t=138,146 modes=min,phr beat=halftime lead=scream_lead,talk_lead,growl_bass chords=dark_pad,brass_stab bass=wobble_bass,growl_bass,neuro_bass comp=riff,stab line=riff,long loud=-12",
        Futurebass "future-bass" "electronic" "kawaii-future"
            "t=140,160 modes=maj,lyd beat=halftime,trap chords=supersaw,square_pluck lead=sine_lead,vocal_chop comp=gate,stab size=4 line=long,synco",
        Garage "garage" "electronic" "uk-garage 2step"
            "t=130,136 modes=min,dor beat=garage chords=organ,house_stab,epiano bass=sub_bass,donk_bass comp=stab line=synco size=4 swing=.2",
        Breakbeat "breakbeat" "electronic" "breaks big-beat"
            "t=120,140 beat=breaks,funk bass=moog_bass,acid_bass chords=rave_stab,crunch_guitar comp=stab,riff line=funk,synco",
        Electro "electro" "electronic" "robot-funk"
            "t=118,130 modes=min,dor beat=four,breaks kit=808 lead=ring_lead,talk_lead chords=synth_brass,chord_stab bass=square_bass,fm_bass line=synco,octaves",
        Eurodance "eurodance" "electronic" "nineties-dance"
            "t=136,148 lead=saw_lead,supersaw,alto_voice chords=chord_stab,digital_keys bass=donk_bass,pulse_bass beat=house comp=stab line=offbeat,octaves",
        Idm "idm" "electronic" "glitch experimental braindance"
            "t=96,160 modes=lyd,dor,phr lead=glitch_synth,fm_pluck,synth_bell chords=space_pad,digital_keys beat=breaks,seven,five,djent line=riff,synco echo=.25",
        Psytrance "psytrance" "electronic" "goa psychedelic-trance"
            "t=140,148 modes=phrdom,phr lead=acid_lead,sync_lead chords=dark_pad bass=moog_bass beat=house line=gallop,sixteenths comp=sustain prog=0.0.0.0|0.0.1.0",

        Lofi "lofi" "hiphop" "lo-fi study studying beats-to-relax"
            "t=68,88 modes=dor,min,maj lead=epiano,vibraphone,guitar,flute,kalimba chords=epiano,piano,jazz_guitar bass=upright_bass,sub_bass arp=kalimba,vibraphone comp=sustain,stab,broken beat=lofi,boombap kit=lofi size=4 swing=.24",
        Hiphop "hip-hop" "hiphop" "rap"
            "t=84,100",
        Boombap "boom-bap" "hiphop" "golden-era nineties-rap"
            "t=86,96 beat=boombap chords=piano,strings.lofi,brass_stab.lofi bass=upright_bass swing=.18",
        Trap "trap" "hiphop" "atlanta 808"
            "t=130,160 modes=min,harm,phr beat=trap kit=808 lead=synth_bell,flute,celesta,dark_pad chords=dark_pad,piano,choir bass=808_bass,808_distorted line=sub808 comp=sustain,broken",
        Drill "drill" "hiphop" "uk-drill"
            "t=138,146 modes=min,harm,phr beat=drill kit=808 lead=piano,strings,choir chords=piano,dark_pad bass=808_bass line=sub808 comp=broken,sustain",
        Phonk "phonk" "hiphop" "drift memphis cowbell"
            "t=128,150 modes=min,phr beat=phonk kit=808 lead=vocal_chop,square_lead chords=dark_pad,vapor_keys.lofi bass=808_distorted line=sub808,riff loud=-12",
        Cloudrap "cloud-rap" "hiphop" "hazy"
            "t=120,140 modes=maj,dor beat=trap kit=808 lead=vocal_chop,glass_pad chords=shimmer_pad,space_pad bass=808_bass line=sub808 rev=.9,.45",
        Gfunk "g-funk" "hiphop" "westcoast west-coast"
            "t=88,98 modes=dor,mix beat=boombap,funk lead=sine_lead.sliding,talk_lead chords=epiano,warm_pad bass=moog_bass line=funk size=4",

        Ambient "ambient" "chill" "meditation-music drone-music"
            "t=54,72 modes=lyd,maj,dor,min lead=bell,glass_pad,music_box,flute,vibraphone chords=warm_pad,glass_pad,choir_pad bass=sub_bass arp=harp,kalimba,music_box beat=none size=4 rev=.92,.42 echo=.2 loud=-18",
        Chillout "chillout" "chill" "lounge-chill sunset"
            "t=84,100 beat=halftime,lofi lead=vibraphone,flute,clean_guitar chords=epiano,warm_pad",
        Downtempo "downtempo" "chill" "trip-hop triphop"
            "t=70,92 modes=min,dor beat=boombap,halftime kit=lofi lead=alto_voice,erhu,theremin,epiano chords=dark_pad,epiano bass=sub_bass,fretless_bass",
        Chillwave "chillwave" "chill" "hazy-summer"
            "t=84,104 modes=maj,lyd lead=sine_lead,chorus_guitar chords=vapor_keys,analog_pad beat=four,halftime",
        Newage "new-age" "chill" "spa healing"
            "t=60,80 modes=maj,lyd lead=pan_flute,harp,singing_bowl,piano chords=air_pad,choir_oo arp=wind_chime,harp beat=none comp=sustain,broken rev=.95,.48",
        Meditation "meditation" "chill" "zen mindfulness yoga"
            "t=46,60 modes=lyd,maj lead=singing_bowl,shakuhachi,temple_bell chords=drone_pad,choir_oo arp=singing_bowl,crystal beat=none line=drone comp=sustain,swell rev=.97,.52 loud=-20",
        Spaceambient "space-ambient" "chill" "cosmos interstellar"
            "t=50,66 modes=lyd,dor lead=theremin,synth_bell,crystal chords=space_pad,shimmer_pad,drone_pad arp=crystal,crotales beat=none line=drone rev=.98,.55",
        Darkambient "dark-ambient" "chill" "abyss void"
            "t=46,60 modes=loc,phr lead=bowed_bass,monk_chant,metal_pad chords=dark_pad,ghost_pad,drone_pad arp=temple_bell beat=none line=drone rev=.98,.52",
        Vaporwave "vaporwave" "chill" "mallsoft aesthetic"
            "t=70,92 modes=maj,dor lead=alto_sax,synth_bell chords=vapor_keys,dx_piano bass=fretless_bass,synth_bass beat=halftime,four size=4 rev=.85,.4 echo=.22",
        Sleep "sleep" "chill" "lullaby bedtime night-night"
            "t=52,66 modes=maj,lyd lead=music_box,celesta,felt_piano chords=felt_piano,warm_pad.dark arp=music_box beat=none comp=broken,sustain line=long loud=-21",

        Jazz "jazz" "jazz" "bebop quartet"
            "t=88,140",
        Swing "swing" "jazz" "bigband big-band"
            "t=132,184 lead=trumpet,clarinet,tenor_sax chords=brass_section,piano comp=charleston,stab",
        Coolblue "cool-jazz" "jazz" "smoky noir detective"
            "t=66,96 modes=dor,min,mel lead=muted_trumpet,tenor_sax,vibraphone beat=swing kit=brush comp=sustain,stab",
        Blues "blues" "jazz" "delta shuffle twelve-bar"
            "t=72,112 modes=mix,dor scale=blues lead=slide_guitar,harmonica,overdrive_guitar,tenor_sax chords=clean_guitar,piano,dobro size=4 beat=rock,swing line=walk,fifth prog=0.0.0.0|3.3.0.0|4.3.0.4",
        Smoothjazz "smooth-jazz" "jazz" "elevator hotel"
            "t=84,104 modes=maj,dor lead=soprano_sax,dx_piano,jazz_guitar chords=dx_piano,warm_pad bass=fretless_bass,finger_bass beat=halftime,funk kit=std line=synco swing=.12",
        Ragtime "ragtime" "jazz" "saloon"
            "t=92,120 modes=maj lead=honky_tonk chords=honky_tonk bass=tuba_bass comp=charleston,waltz line=fifth beat=train swing=.15 prog=0.3.4.0|0.5.1.4",
        Gypsyjazz "gypsy-jazz" "jazz" "manouche"
            "t=180,216 modes=harm,min lead=violin,nylon_guitar,clarinet chords=nylon_guitar comp=skank,strum line=fifth,walk beat=none",

        Pop "pop" "pop" "chart radio"
            "t=96,128",
        Synthpop "synth-pop" "pop" "eighties-pop"
            "t=108,128 lead=square_lead,synth_brass chords=analog_pad,digital_keys bass=pulse_bass,synth_bass beat=four,rock kit=909 comp=pulse,stab",
        Kpop "k-pop" "pop" "idol"
            "t=100,132 lead=supersaw,vocal_chop,alto_voice chords=digital_keys,chord_stab,supersaw bass=808_bass,synth_bass beat=four,trap,funk comp=stab,gate",
        Funk "funk" "pop" "groovy groove"
            "t=96,116 modes=dor,mix lead=clavinet,alto_sax,talk_lead chords=funk_guitar,clavinet,brass_stab bass=slap_bass,finger_bass comp=stab,skank line=funk beat=funk size=4",
        Disco "disco" "pop" "seventies boogie"
            "t=112,126 modes=min,dor,maj lead=violins,soprano,trumpet chords=funk_guitar,violins,epiano bass=finger_bass beat=disco line=octaves comp=skank,stab size=4",
        Soul "soul" "pop" "motown"
            "t=78,108 modes=maj,dor lead=alto_voice,tenor_sax,rock_organ chords=rock_organ,wurlitzer,clean_guitar bass=finger_bass comp=stab,sustain line=synco size=4",
        Rnb "rnb" "pop" "r&b slow-jam"
            "t=66,88 modes=dor,min,maj lead=alto_voice,dx_piano chords=suitcase_piano,warm_pad bass=808_bass,synth_sub beat=halftime,lofi size=4 comp=sustain,broken",
        Gospel "gospel" "pop" "praise"
            "t=76,120 modes=maj,mix lead=alto_voice,rock_organ,choir chords=drawbar_organ,piano,choir bass=finger_bass comp=stab,sustain size=4 prog=0.3.0.4|0.5.1.4|3.2.1.0 swing=.14",
        Citypop "city-pop" "pop" "tokyo-night"
            "t=100,118 modes=maj,dor,lyd lead=dx_piano,soprano_sax,chorus_guitar chords=suitcase_piano,funk_guitar bass=slap_bass,finger_bass beat=funk,disco size=4 line=funk,synco",
        Anthem "anthem" "pop" "festival singalong"
            "t=120,132 lead=supersaw,brass_section,choir chords=supersaw,piano beat=four,rock comp=pulse,strum prog=0.4.5.3|5.3.0.4 loud=-13",

        Folk "folk" "folk" "acoustic campfire-song"
            "t=88,116",
        Country "country" "folk" "nashville cowboy-song"
            "t=96,132 modes=maj,mix lead=fiddle,dobro,harmonica,slide_guitar chords=steel_guitar beat=train comp=strum line=fifth prog=0.3.4.0|0.4.5.3",
        Bluegrass "bluegrass" "folk" "hoedown"
            "t=140,176 modes=maj,mix lead=banjo,fiddle,mandolin chords=banjo,steel_guitar bass=upright_bass beat=train comp=broken,strum line=fifth",
        Celtic "celtic" "folk" "irish scottish jig"
            "t=108,140 modes=dor,mix,maj lead=tin_whistle,fiddle,uilleann_pipes chords=celtic_harp,steel_guitar bass=upright_bass,cello beat=six8,tribal kit=hand comp=strum,broken prog=0.6.0.3|0.3.6.0",
        Tavern "tavern" "folk" "medieval-inn bard"
            "t=100,132 modes=dor,mix lead=recorder,fiddle,lute,accordion chords=lute,accordion bass=upright_bass,bassoon beat=six8,march kit=hand comp=strum,waltz",
        Medieval "medieval" "folk" "castle knight"
            "t=76,108 modes=dor,phr,mix lead=recorder,oboe,lute chords=lute,harp,reed_organ bass=bowed_bass beat=march,tribal kit=hand comp=sustain,broken line=drone,fifth",
        Sea "sea-shanty" "folk" "pirate sailor shanty"
            "t=96,128 modes=dor,min lead=accordion,fiddle,tin_whistle,monk_chant chords=accordion,steel_guitar bass=upright_bass,tuba_bass beat=six8,march comp=strum,stab",
        Western "western" "folk" "cowboy desert-duel frontier"
            "t=76,108 modes=min,dor,harm lead=whistle_lead,harmonica,trumpet,surf_guitar chords=steel_guitar,surf_guitar arp=jaw_harp,hand_bell beat=train,march comp=strum,gallop line=fifth,gallop rev=.75,.34",
        Polka "polka" "folk" "oompah"
            "t=116,136 modes=maj lead=accordion,clarinet chords=accordion bass=tuba_bass comp=skank line=fifth beat=ska prog=0.4.4.0|0.3.4.0",

        Latin "latin" "latin" "fiesta"
            "t=96,120",
        Salsa "salsa" "latin" "mambo cuban"
            "t=168,200 lead=trumpet,flute,piano chords=piano beat=salsa comp=montuno line=tumbao",
        Bossa "bossa-nova" "latin" "brazil ipanema"
            "t=116,140 modes=maj,dor,mel lead=flute,alto_voice,soprano_sax chords=nylon_guitar,epiano beat=bossa comp=stab line=fifth size=4",
        Samba "samba" "latin" "carnival rio"
            "t=96,110 modes=maj,min lead=piccolo,trumpet chords=nylon_guitar,ukulele beat=samba comp=strum,skank line=synco",
        Tango "tango" "latin" "argentine"
            "t=112,132 modes=harm,min lead=accordion,violin chords=accordion,staccato_strings bass=contrabass beat=march comp=pulse,stab line=synco",
        Flamenco "flamenco" "latin" "spanish andalusian"
            "t=100,140 modes=phrdom,phr lead=nylon_guitar,soprano chords=nylon_guitar bass=upright_bass beat=six8,tribal kit=hand comp=strum,broken prog=0.6.5.4|0.1.2.1",
        Reggaeton "reggaeton" "latin" "dembow perreo"
            "t=88,100 modes=min,dor beat=dembow kit=808 lead=pluck_synth,vocal_chop chords=square_pluck,dark_pad bass=808_bass line=synco",
        Reggae "reggae" "latin" "jamaica rasta"
            "t=70,86 modes=maj,dor lead=melodica,rock_organ,trombone chords=clean_guitar,rock_organ bass=finger_bass beat=reggae comp=skank line=synco,walk",
        Dub "dub" "latin" "echo-chamber"
            "t=68,84 modes=min,dor lead=melodica chords=clean_guitar,organ bass=synth_sub,finger_bass beat=reggae comp=skank line=synco echo=.35 rev=.8,.35",
        Ska "ska" "latin" "upstroke"
            "t=148,176 modes=maj,mix lead=trumpet,trombone,alto_sax chords=clean_guitar beat=ska comp=skank line=walk",
        Afrobeat "afrobeat" "latin" "afrobeats lagos"
            "t=98,112 modes=dor,mix,maj lead=trumpet,tenor_sax,kalimba,marimba chords=funk_guitar,epiano bass=finger_bass beat=afro kit=afro comp=stab,montuno line=synco",
        Amapiano "amapiano" "latin" "log-drum"
            "t=110,115 modes=min,dor lead=flute,sax_stab,vocal_chop,epiano chords=epiano,warm_pad bass=donk_bass,808_bass beat=amapiano kit=afro comp=stab,sustain line=synco size=4",

        Japanese "japanese" "world" "japan samurai sakura"
            "t=72,108 modes=min scale=hira lead=shakuhachi,koto,shamisen chords=koto,strings arp=koto,temple_bell kit=east beat=tribal,none",
        Chinese "chinese" "world" "china dynasty"
            "t=72,108 modes=maj scale=penta lead=erhu,guzheng,pipa,recorder chords=guzheng,strings arp=guzheng kit=east beat=march,none",
        Indian "indian" "world" "raga bollywood"
            "t=80,120 modes=phrdom,lyd,dor lead=sitar,veena,shakuhachi chords=tanpura bass=tanpura beat=tribal kit=hand comp=sustain,broken line=drone prog=0.0.0.0",
        Arabic "arabic" "world" "middle-eastern bazaar oasis"
            "t=86,120 modes=dbl,phrdom,hung lead=oud,duduk,zurna,violin chords=oud,santur bass=upright_bass beat=afro,tribal kit=hand comp=broken,strum prog=0.0.1.0|0.1.0.6",
        African "african" "world" "savanna village"
            "t=96,124 modes=maj,mix scale=penta lead=kora,balafon,kalimba chords=kora,marimba arp=balafon beat=afro,tribal kit=afro comp=montuno,broken",
        Andean "andean" "world" "incan mountain"
            "t=88,116 modes=min,dor scale=penta lead=pan_flute,ocarina chords=charango bass=upright_bass beat=march,six8 kit=hand comp=strum",
        Nordic "nordic" "world" "viking norse"
            "t=72,104 modes=dor,min,phr lead=morin_khuur,monk_chant,bowed_bass,french_horn chords=monk_chant,cellos,drone_pad bass=bowed_bass beat=war,tribal kit=war comp=sustain,ostinato line=drone,fifth",
        Slavic "slavic" "world" "russian balkan"
            "t=104,150 modes=harm,ukr,hung lead=balalaika,accordion,violin,clarinet chords=balalaika,accordion bass=tuba_bass,contrabass beat=ska,march comp=skank,strum line=fifth",
        Greek "greek" "world" "mediterranean taverna"
            "t=100,140 modes=ukr,dbl,min lead=bouzouki,clarinet chords=bouzouki bass=upright_bass beat=march,seven comp=strum,tremolo",
        Hawaiian "hawaiian" "world" "island tropical luau"
            "t=80,108 modes=maj lead=slide_guitar,ukulele chords=ukulele bass=upright_bass beat=bossa,none comp=strum swing=.18",
        Tribal "tribal" "world" "ritual drums jungle-drums"
            "t=92,132 modes=phr,dor scale=penta lead=didgeridoo,pan_flute,monk_chant chords=monk_chant,drone_pad arp=balafon,wood_block beat=tribal,war,afro kit=war line=drone comp=sustain",

        Chiptune "chiptune" "retro" "8-bit 8bit nes gameboy"
            "t=120,160",
        Arcade "arcade" "retro" "coin-op highscore"
            "t=140,176 lead=chip_lead,sid_lead chords=chip_arp beat=punk,four comp=broken,arp16",
        Sixteenbit "16-bit" "retro" "16bit snes megadrive"
            "t=108,140 lead=fm_lead,synth_brass,pulse_lead chords=digital_keys,synth_strings bass=fm_bass arp=synth_bell kit=std",
        Synthwave "synthwave" "retro" "80s neon outrun retrowave"
            "t=92,118 modes=min,dor,mix lead=lead,supersaw,pluck_synth chords=warm_pad,supersaw bass=synth_bass arp=pluck_synth,glockenspiel comp=sustain,pulse beat=four,rock kit=909 line=octaves,eighths,synco echo=.18 loud=-15 rev=.6,.22",
        Darksynth "darksynth" "retro" "cyberpunk slasher"
            "t=104,132 modes=phr,min,harm lead=hard_lead,scream_lead,sync_lead chords=dark_pad,supersaw.distorted bass=reese_bass,neuro_bass,moog_bass beat=four,halftime comp=pulse,gate line=sixteenths,riff loud=-13",
        Outrun "outrun" "retro" "racing drive highway"
            "t=108,126 lead=saw_lead,lead_guitar chords=analog_pad arp=trance_pluck line=octaves beat=four,rock comp=pulse",

        Menu "menu" "game" "title-screen lobby"
            "t=84,104 modes=maj,lyd lead=celesta,vibraphone,synth_bell chords=warm_pad,epiano beat=halftime,none comp=broken,sustain",
        Shop "shop" "game" "store market merchant"
            "t=104,128 modes=maj,mix lead=ocarina,marimba,accordion chords=ukulele,clavinet bass=upright_bass,tuba_bass beat=bossa,train comp=skank line=walk swing=.2",
        Town "town" "game" "village overworld"
            "t=92,116 modes=maj,lyd,mix lead=flute,oboe,ocarina chords=harp,nylon_guitar,pizzicato beat=march,none comp=broken,strum",
        Exploration "exploration" "game" "wander discovery openworld"
            "t=68,92 modes=lyd,dor lead=flute,french_horn,piano chords=slow_strings,warm_pad arp=harp,celesta beat=none comp=sustain,broken rev=.85,.38",
        Dungeon "dungeon" "game" "crypt catacomb"
            "t=64,90 modes=phr,loc,harm lead=bassoon,bass_clarinet,temple_bell chords=cellos,monk_chant,dark_pad bass=bowed_bass beat=pulse,tribal kit=war comp=sustain,ostinato line=drone,long rev=.95,.45",
        Stealth "stealth" "game" "sneak infiltrate heist"
            "t=84,104 modes=min,harm,dor lead=bass_clarinet,vibraphone,muted_trumpet chords=pizzicato,muted_guitar bass=upright_bass,muted_bass beat=swing,pulse kit=brush comp=stab,ostinato line=walk,synco loud=-19",
        Chase "chase" "game" "pursuit escape"
            "t=164,196 modes=min,hung,phrdom lead=violins,trumpet,scream_lead chords=staccato_strings,brass_stab bass=contrabass,finger_bass beat=dnb,punk,gallop comp=ostinato,pulse line=sixteenths,walk",
        Horror "horror" "game" "haunted scary creepy"
            "t=50,80 modes=loc,dbl,hung lead=theremin,music_box,violin.wobbly,toy_piano chords=tremolo_strings,ghost_pad,metal_pad arp=music_box,harmonics bass=bowed_bass beat=pulse,none kit=war comp=swell,sustain line=drone rev=.97,.5",
        Victory "victory" "game" "fanfare win celebration"
            "t=112,136 modes=maj,lyd,mix lead=trumpet,brass_section,glockenspiel chords=brass,strings beat=march,rock kit=orch comp=pulse,stab prog=0.3.4.0|0.4.0.0 loud=-13",
        Gameover "game-over" "game" "defeat lose death-screen"
            "t=56,76 modes=min,harm lead=oboe,cello,music_box chords=slow_strings,felt_piano beat=none comp=sustain line=long prog=0.3.0.4|0.5.3.4",
        Puzzle "puzzle" "game" "thinking brain casual"
            "t=92,116 modes=lyd,maj,dor lead=marimba,kalimba,celesta chords=pizzicato,marimba bass=upright_bass beat=none,bossa comp=broken,montuno",
        Cartoon "cartoon" "game" "comedy slapstick"
            "t=120,156 modes=maj,lyd,mix lead=xylophone,piccolo,clarinet,tin_whistle chords=pizzicato,honky_tonk bass=tuba_bass,bassoon beat=ska,train comp=skank,stab line=fifth,walk",
        Racing "racing" "game" "race speed turbo"
            "t=148,174 lead=saw_lead,lead_guitar chords=supersaw,crunch_guitar bass=rock_bass,pulse_bass beat=dnb,four,punk comp=pulse line=eighths,sixteenths",
    }
}

/// What a family plays unless the style says otherwise.
pub(crate) const FAMILIES: &[(&str, &str)] = &[
    ("orchestral", "t=72,108 modes=min,maj,dor lead=violins,french_horn,flute,cello,oboe,grand_piano chords=strings,cellos,choir_pad,harp,grand_piano bass=contrabass,cellos,bowed_bass arp=harp,pizzicato,piano comp=sustain,pulse beat=none kit=orch line=long,fifth rev=.8,.3 echo=0 loud=-16"),
    ("heavy", "t=132,170 modes=min,phr,harm,phrdom lead=lead_guitar chords=distortion_guitar,metal_guitar,palm_mute bass=metal_bass,rock_bass arp=lead_guitar comp=riff beat=metal,double,gallop kit=metal line=riff,eighths rev=.4,.14 echo=0 loud=-12 power=1 follow=1 hum=.3 prog=0.0.5.6|0.0.1.0|0.5.3.4|0.6.5.6"),
    ("rock", "t=108,140 modes=maj,min,mix,dor lead=overdrive_guitar,lead_guitar,rock_organ chords=crunch_guitar,clean_guitar,steel_guitar bass=pick_bass,rock_bass,finger_bass arp=clean_guitar comp=strum,pulse,riff beat=rock,halftime kit=rock line=eighths,fifth rev=.45,.18 echo=.05 loud=-13 power=1"),
    ("electronic", "t=120,132 modes=min,dor,mix lead=supersaw,saw_lead,pluck_synth chords=analog_pad,house_stab,supersaw bass=synth_bass,pulse_bass arp=trance_pluck,pluck_synth comp=pulse,sustain,stab beat=four kit=909 line=offbeat,octaves rev=.55,.22 echo=.14 loud=-13 hum=0"),
    ("hiphop", "t=80,100 modes=min,dor,harm lead=epiano,flute,synth_bell chords=epiano,piano,dark_pad bass=808_bass,sub_bass arp=synth_bell,kalimba comp=sustain,stab,broken beat=boombap kit=std line=synco,sub808 size=3 rev=.4,.18 echo=.08 loud=-13"),
    ("chill", "t=70,96 modes=maj,lyd,dor,min lead=vibraphone,flute,epiano,felt_piano,nylon_guitar chords=warm_pad,epiano,felt_piano bass=sub_bass,fretless_bass,upright_bass arp=kalimba,harp comp=sustain,broken beat=halftime kit=lofi line=long,fifth size=4 rev=.75,.34 echo=.16 loud=-17"),
    ("jazz", "t=88,140 modes=dor,maj,mix,mel lead=vibraphone,piano,clarinet,flute,tenor_sax,muted_trumpet chords=piano,epiano,jazz_guitar bass=upright_bass arp=piano comp=stab,charleston beat=swing kit=brush line=walk size=4 swing=.33 rev=.35,.16 echo=0 loud=-17 prog=1.4.0.5|1.4.0.0|0.5.1.4"),
    ("pop", "t=96,128 modes=maj,min,mix lead=piano,supersaw,steel_guitar,marimba,violin,clean_guitar chords=steel_guitar,piano,warm_pad,nylon_guitar bass=synth_bass,finger_bass arp=marimba,pluck_synth comp=stab,pulse,broken,strum beat=rock,four kit=std line=eighths,synco,fifth rev=.5,.2 echo=.08 loud=-14 prog=0.4.5.3|5.3.0.4|0.5.3.4|3.0.4.5"),
    ("folk", "t=88,116 modes=maj,dor,mix lead=fiddle,flute,harmonica,mandolin chords=steel_guitar,nylon_guitar bass=upright_bass arp=mandolin,dulcimer comp=strum,broken beat=train,none kit=brush line=fifth rev=.45,.18 echo=0 loud=-16"),
    ("latin", "t=96,120 modes=maj,min,dor lead=trumpet,flute,marimba chords=nylon_guitar,piano bass=finger_bass,upright_bass arp=marimba,nylon_guitar comp=stab,strum,montuno beat=salsa kit=latin line=tumbao,synco rev=.45,.18 echo=.05 loud=-14"),
    ("world", "t=80,116 modes=dor,min,maj lead=flute,oud,koto,erhu,duduk,sitar chords=harp,strings,lute bass=upright_bass,bowed_bass arp=harp comp=broken,sustain beat=tribal kit=hand line=drone,fifth rev=.75,.3 echo=.08 loud=-16"),
    ("retro", "t=112,150 modes=maj,mix,min lead=chip_lead chords=chip_square,chip_lead bass=chip_bass arp=chip_arp comp=broken,stab,arp16 beat=four,rock,punk kit=chip line=octaves,eighths,synco rev=.15,.06 echo=.1 loud=-15 hum=0"),
    ("game", "t=88,120 modes=maj,dor,min lead=flute,celesta,marimba chords=strings,warm_pad,harp bass=upright_bass,sub_bass arp=harp,celesta comp=broken,sustain beat=none kit=std line=long,fifth rev=.7,.28 echo=.06 loud=-16"),
];

/// Kick, snare, hat and percussion steps, four to a beat.
pub(crate) const GROOVES: &[(&str, [&str; 4])] = &[
    ("none", ["", "", "", ""]),
    (
        "four",
        [
            "x...x...x...x...",
            "....x.......x...",
            "..x...x...x...x.",
            "",
        ],
    ),
    (
        "rock",
        [
            "x.......x.x.....",
            "....x.......x...",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "punk",
        [
            "x...x.x.x...x.x.",
            "....x.......x...",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "metal",
        [
            "x.x.x.x.x.x.x.x.",
            "....x.......x...",
            "x...x...x...x...",
            "",
        ],
    ),
    (
        "double",
        [
            "xxxxxxxxxxxxxxxx",
            "....x.......x...",
            "x...x...x...x...",
            "",
        ],
    ),
    (
        "blast",
        [
            "x.x.x.x.x.x.x.x.",
            ".x.x.x.x.x.x.x.x",
            "xxxxxxxxxxxxxxxx",
            "",
        ],
    ),
    (
        "breakdown",
        [
            "x..x..x.....x.x.",
            "........x.......",
            "x...x...x...x...",
            "",
        ],
    ),
    (
        "djent",
        [
            "x.xx..x.x.xx..x.",
            "....x.......x...",
            "x...x...x...x...",
            "",
        ],
    ),
    (
        "gallop",
        [
            "x.xxx.xxx.xxx.xx",
            "....x.......x...",
            "x...x...x...x...",
            "",
        ],
    ),
    (
        "halftime",
        [
            "x.........x.....",
            "........x.......",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "war",
        [
            "x..x..x.x..x..x.",
            "....x.......x.xx",
            "",
            "x.x.xx.xx.x.xx.x",
        ],
    ),
    ("march", ["x.......x.......", "x.xxx.x.x.xxx.xx", "", ""]),
    (
        "trailer",
        [
            "x.......x.....x.",
            "........x.......",
            "",
            "x..x..x...x..x..",
        ],
    ),
    (
        "boombap",
        [
            "x......x..x.....",
            "....x.......x...",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "lofi",
        [
            "x.........x..x..",
            "....x.......x...",
            "x.x.x.xxx.x.x.x.",
            "",
        ],
    ),
    (
        "trap",
        [
            "x......x.x......",
            "........x.......",
            "x.x.x.xxx.x.xxxx",
            "",
        ],
    ),
    (
        "drill",
        [
            "x.....x....x....",
            "........x......x",
            "x..x..x.x..x..x.",
            "",
        ],
    ),
    (
        "phonk",
        [
            "x..x..x.x.x..x..",
            "....x.......x...",
            "x.x.x.x.x.x.x.x.",
            "x..x..x...x.x...",
        ],
    ),
    (
        "dnb",
        [
            "x.........x.....",
            "....x.......x...",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "jungle",
        [
            "x.x.......xx....",
            "....x..x.x..x..x",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "breaks",
        [
            "x.x.......x.....",
            "....x..x.x..x...",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "house",
        [
            "x...x...x...x...",
            "....x.......x...",
            "..x...x...x...x.",
            "x.xxx.xxx.xxx.xx",
        ],
    ),
    (
        "techno",
        [
            "x...x...x...x...",
            "....x.......x...",
            "..x...x...x...x.",
            "x.xx.xx.x.xx.xx.",
        ],
    ),
    (
        "hardstyle",
        [
            "x...x...x...x...",
            "....x.......x...",
            "..x...x...x...x.",
            "",
        ],
    ),
    (
        "garage",
        [
            "x......x..x.....",
            "....x.......x...",
            "..x..x.x..x..x.x",
            "",
        ],
    ),
    (
        "disco",
        [
            "x...x...x...x...",
            "....x.......x...",
            "x.xxx.xxx.xxx.xx",
            "",
        ],
    ),
    (
        "funk",
        [
            "x.x.....x.x..x..",
            "....x..x.x..x...",
            "xxxxxxxxxxxxxxxx",
            "",
        ],
    ),
    (
        "reggae",
        [
            "........x.......",
            "........x.......",
            "..x...x...x...x.",
            "",
        ],
    ),
    (
        "ska",
        [
            "x...x...x...x...",
            "....x.......x...",
            "..x...x...x...x.",
            "",
        ],
    ),
    (
        "dembow",
        [
            "x...x...x...x...",
            "...x..x....x..x.",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "bossa",
        [
            "x..xx..xx..xx..x",
            "x..x..x...x..x..",
            "x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "samba",
        [
            "x..xx..xx..xx..x",
            "..x..x.x.x..x.x.",
            "xxxxxxxxxxxxxxxx",
            "",
        ],
    ),
    (
        "salsa",
        [
            "...x....x..x....",
            "..x...x.x.......",
            "x.x.x.x.x.x.x.x.",
            "x..x..x...x.x...",
        ],
    ),
    (
        "afro",
        [
            "x..x..x...x.....",
            "....x..x....x...",
            "x.xx.x.xx.xx.x.x",
            "..x..x.x..x..x.x",
        ],
    ),
    (
        "amapiano",
        [
            "x...x...x...x...",
            "........x.......",
            "..x.x.x...x.x.x.",
            "...x..x....x..x.",
        ],
    ),
    (
        "swing",
        [
            "x.......x.......",
            "..........x.....",
            "x...x.x.x...x.x.",
            "",
        ],
    ),
    ("train", ["x.......x.......", "x.xxx.xxx.xxx.xx", "", ""]),
    (
        "tribal",
        [
            "x..x..x.x..x..x.",
            "......x.......x.",
            "",
            "x.xxx.x.x.xxx.x.",
        ],
    ),
    ("pulse", ["x..x............", "", "", ""]),
    (
        "waltz",
        ["x...........", "....x...x...", "x...x.x.x...", ""],
    ),
    (
        "six8",
        [
            "x.....x.....",
            "......x.....",
            "x.x.x.x.x.x.",
            "x..x..x..x..",
        ],
    ),
    (
        "five",
        [
            "x.......x...x.......",
            "....x...........x...",
            "x.x.x.x.x.x.x.x.x.x.",
            "",
        ],
    ),
    (
        "seven",
        ["x.....x...x...", "....x.......x.", "x.x.x.x.x.x.x.", ""],
    ),
];

/// One drum of a kit: sound, pitch in Hz, ring time and brightness.
pub(crate) type Piece = (Drum, f64, f64, f64);

const HAT: Piece = (Drum::Hat, 205.3, 0.06, 0.4);

/// The drums that play a groove's four lines.
pub(crate) const KITS: &[(&str, [Piece; 4])] = &[
    (
        "std",
        [
            (Drum::Kick, 52.0, 0.42, 0.4),
            (Drum::Snare, 190.0, 0.2, 0.55),
            HAT,
            (Drum::Shaker, 200.0, 0.08, 0.5),
        ],
    ),
    (
        "rock",
        [
            (Drum::Kick, 55.0, 0.4, 0.6),
            (Drum::Snare, 180.0, 0.28, 0.7),
            HAT,
            (Drum::Tambourine, 200.0, 0.14, 0.5),
        ],
    ),
    (
        "metal",
        [
            (Drum::Kick, 58.0, 0.22, 1.0),
            (Drum::Snare, 200.0, 0.24, 0.85),
            (Drum::Ride, 205.3, 0.35, 0.6),
            (Drum::China, 205.3, 0.6, 0.6),
        ],
    ),
    (
        "808",
        [
            (Drum::Boom, 46.0, 0.9, 0.3),
            (Drum::Clap, 190.0, 0.24, 0.6),
            HAT,
            (Drum::Cowbell, 540.0, 0.22, 0.5),
        ],
    ),
    (
        "909",
        [
            (Drum::Kick, 54.0, 0.36, 0.6),
            (Drum::Clap, 190.0, 0.2, 0.55),
            (Drum::OpenHat, 205.3, 0.16, 0.5),
            (Drum::Shaker, 200.0, 0.06, 0.6),
        ],
    ),
    (
        "lofi",
        [
            (Drum::Kick, 50.0, 0.35, 0.15),
            (Drum::Rim, 190.0, 0.12, 0.3),
            (Drum::Hat, 180.0, 0.05, 0.1),
            (Drum::Shaker, 200.0, 0.07, 0.2),
        ],
    ),
    (
        "brush",
        [
            (Drum::Kick, 55.0, 0.3, 0.15),
            (Drum::Cabasa, 190.0, 0.16, 0.2),
            (Drum::Ride, 205.3, 0.3, 0.3),
            (Drum::Rim, 200.0, 0.08, 0.3),
        ],
    ),
    (
        "orch",
        [
            (Drum::Timpani, 65.4, 1.3, 0.5),
            (Drum::Snare, 210.0, 0.25, 0.6),
            (Drum::Triangle, 700.0, 0.7, 0.5),
            (Drum::Taiko, 75.0, 0.9, 0.5),
        ],
    ),
    (
        "war",
        [
            (Drum::Taiko, 55.0, 1.1, 0.6),
            (Drum::Taiko, 105.0, 0.4, 0.8),
            (Drum::Anvil, 320.0, 0.25, 0.5),
            (Drum::Tom, 90.0, 0.35, 0.6),
        ],
    ),
    (
        "latin",
        [
            (Drum::Kick, 55.0, 0.3, 0.3),
            (Drum::Conga, 260.0, 0.18, 0.5),
            (Drum::Cabasa, 200.0, 0.09, 0.6),
            (Drum::Clave, 2500.0, 0.1, 0.5),
        ],
    ),
    (
        "afro",
        [
            (Drum::Kick, 52.0, 0.38, 0.3),
            (Drum::Snap, 190.0, 0.1, 0.5),
            (Drum::Shaker, 200.0, 0.07, 0.6),
            (Drum::Conga, 215.0, 0.22, 0.5),
        ],
    ),
    (
        "hand",
        [
            (Drum::Conga, 130.0, 0.35, 0.4),
            (Drum::Bongo, 320.0, 0.16, 0.6),
            (Drum::Shaker, 200.0, 0.07, 0.5),
            (Drum::Woodblock, 880.0, 0.08, 0.5),
        ],
    ),
    (
        "east",
        [
            (Drum::Taiko, 65.0, 1.0, 0.5),
            (Drum::Woodblock, 700.0, 0.12, 0.5),
            (Drum::Triangle, 600.0, 0.5, 0.4),
            (Drum::Gong, 90.0, 3.0, 0.4),
        ],
    ),
    (
        "chip",
        [
            (Drum::Kick, 60.0, 0.18, 0.8),
            (Drum::Snare, 220.0, 0.12, 0.3),
            (Drum::Hat, 240.0, 0.035, 0.7),
            (Drum::Clap, 190.0, 0.08, 0.5),
        ],
    ),
    (
        "industrial",
        [
            (Drum::Impact, 50.0, 0.35, 0.8),
            (Drum::Anvil, 260.0, 0.35, 0.6),
            HAT,
            (Drum::China, 205.3, 0.3, 0.7),
        ],
    ),
];
