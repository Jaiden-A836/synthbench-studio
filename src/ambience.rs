//! Background soundscapes of any length. Continuous beds are filtered noise or
//! drones; discrete events (drops, crackles, chirps) are scattered at random.

use clap::ValueEnum;

use crate::instruments::from_spec;
use crate::mood::Mood;
use crate::score::{Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Wave};
use crate::theory::{note_name, Key};
use crate::{seed_from, spec};

library! {
    /// A place or a texture. Those without layers are designed in code below.
    Kind {
        Rain "rain" "weather" "rainy drizzle"
            "",
        Storm "storm" "weather" "thunderstorm"
            "",
        Wind "wind" "weather" "windy breeze"
            "",
        Ocean "ocean" "water" "sea beach waves shore"
            "",
        Stream "stream" "water" "river creek brook"
            "",
        Fire "fire" "cozy" "campfire fireplace"
            "",
        Forest "forest" "nature" "woods birds"
            "",
        Night "night" "nature" "crickets evening"
            "",
        Cave "cave" "underground" "cavern grotto"
            "",
        City "city" "urban" "street traffic"
            "",
        Space "space" "scifi" "cosmos galaxy"
            "",
        Drone "drone" "mood" "hum"
            "",
        Drizzle "drizzle" "weather" "light-rain"
            "wide pink bp=3500,.4 lfo=.1,.2 g=.25; ev sine sl=7 f=1500~5000 d=.01 gap=.09 g=.14 pans=3; room=.3,.12",
        Downpour "downpour" "weather" "heavy-rain monsoon"
            "use=rain; wide noise bp=3800,.3 lfo=.09,.25 g=.28; wide brown lp=900 lfo=.05,.4 g=.35; room=.4,.15",
        ThunderDistant "thunder-distant" "weather" "rumbling"
            "use=rain; ev brown lp=220 e=.4,1.5,.3,2 f=80 d=2.5 gap=7 g=.9; room=.9,.35",
        Blizzard "blizzard" "weather" "snowstorm whiteout"
            "wide pink bp=900,1.6 lfo=.23,1.6 g=.6; wide noise bp=4200,.8 lfo=.31,.8 g=.18; wide brown lp=300 lfo=.11,.7 g=.45; room=.5,.2",
        Snow "snow" "weather" "snowfall winter-quiet"
            "wide pink lp=600 lfo=.05,.4 g=.3; ev glass k=1.5 f=2500~4000 gap=2.5 g=.04 pans=3; room=.7,.3",
        Gale "gale" "weather" "hurricane tornado"
            "wide pink bp=500,2.2 lfo=.27,1.8 g=.65; wide noise bp=1800,3 lfo=.19,1.4 g=.22; wide brown lp=250 lfo=.13,1 g=.6; room=.5,.18",
        Desert "desert" "nature" "sand dunes"
            "wide pink bp=700,1.2 lfo=.07,1.1 g=.35; wide noise hp=5000 lfo=.12,.5 g=.04; ev sine f=1800~2400 sl=-5 d=.12 gap=9 g=.06 syl=1~3 pans=2; room=.6,.2",
        Meadow "meadow" "nature" "field grassland summer-day"
            "wide pink bp=900,.5 lfo=.08,.7 g=.2; ev sine f=2200~4500 sl=8 d=.07 gap=1.6 g=.12 syl=2~6 step=2 pans=4; ev saw f=190~240 bp=2000,2 trem=45,.6 e=.4,.3,.8,.5 d=1.5 gap=6 g=.04 pans=2; room=.4,.18",
        Jungle "jungle" "nature" "rainforest tropical"
            "use=forest; wide noise bp=6000,4 lfo=.4,.3 g=.08; ev saw vowel=a f=400~900 sl=-7 e=.03,.2,.4,.1 d=.3 gap=4 g=.1 syl=2~4 step=-1 pans=3; ev square vowel=o f=100~180 trem=30,1 d=.15 gap=2 g=.1 syl=2~3 pans=2; room=.7,.3",
        Swamp "swamp" "nature" "marsh bog frogs"
            "wide brown lp=300 lfo=.04,.3 g=.35; wide noise bp=5200,9 lfo=.6,.2 g=.06; ev square vowel=o f=80~130 trem=38,1 d=.18 gap=1.3 g=.16 syl=1~3 pans=4; ev square vowel=a f=170~260 trem=50,1 d=.08 gap=2 g=.1 syl=2~4 pans=2; ev sine sl=12 f=200~700 d=.05 gap=1.5 g=.14 pans=3; room=.5,.22",
        Mountain "mountain" "nature" "peak summit highland"
            "wide pink bp=500,1.5 lfo=.09,1.3 g=.42; wide brown lp=200 g=.3; ev saw vowel=a f=900~1300 sl=-9 e=.05,.3,.5,.2 d=.6 gap=11 g=.07 pans=2; room=.9,.3",
        WinterNight "winter-night" "nature" "frozen-night"
            "wide pink bp=650,1.8 lfo=.08,1 g=.3; ev sine vowel=u f=330~400 sl=-2 e=.07,.2,.7,.2 d=.4 gap=8 g=.14 syl=2 pans=2; ev wood f=300~900 k=.04 gap=5 g=.08 pans=3; room=.8,.3",
        Dawn "dawn" "nature" "sunrise morning birdsong"
            "wide pink lp=900 lfo=.05,.4 g=.14; ev sine f=2000~3200 sl=6 d=.1 gap=.9 g=.14 syl=3~7 step=3 pans=4; ev sine f=3500~5500 sl=-8 d=.05 gap=1.2 g=.07 syl=4~9 pans=3; ev sine vowel=u f=450~600 d=.35 e=.05,.2,.6,.15 gap=5 g=.12 syl=3 step=-2 pans=2; room=.55,.22",
        Frogs "frogs" "nature" "pond-night"
            "use=night; ev square vowel=o f=90~160 trem=42,1 d=.16 gap=.7 g=.14 syl=1~3 pans=5; room=.4,.16",
        Beehive "beehive" "nature" "bees insects"
            "wide saw bp=900,3 lfo=.7,.6 g=.1; ev saw f=170~260 vib=9,.8 trem=40,.5 lp=2500 e=.5,.4,.8,.7 d=2 gap=.8 g=.11 pans=5",
        Farm "farm" "nature" "countryside barnyard"
            "use=meadow; ev saw vowel=o f=110~160 sl=-3 e=.2,.3,.8,.3 d=1.2 gap=12 g=.12; ev saw vowel=a f=500~650 nz=.2 dr=4 e=.02,.1,.5,.05 d=.18 gap=8 g=.07 syl=3 step=2; ev sine f=900~1300 sl=-6 d=.12 gap=4 g=.06 syl=2~4",
        Waterfall "waterfall" "water" "cascade falls"
            "wide noise lp=3500 lfo=.06,.15 g=.45; wide pink bp=700,.4 lfo=.09,.3 g=.45; wide brown lp=350 g=.5; ev sine sl=12 f=400~1600 d=.03 gap=.05 g=.07 pans=4; room=.6,.2",
        Underwater "underwater" "water" "deep-sea diving aquatic"
            "wide brown lp=320 lfo=.08,.8 g=.6; wide sine f=55 lfo=.1,.5 lp=200 g=.1; ev sine sl=14 f=180~900 d=.07 gap=.5 g=.16 syl=2~7 step=2 pans=4; ev sine vib=3,2 f=200~500 e=.8,.5,.7,1 d=2.5 gap=9 g=.1; room=.85,.45",
        Harbor "harbor" "water" "port dock marina seagulls"
            "use=ocean; ev saw vowel=a f=900~1200 sl=-6 e=.03,.2,.5,.1 d=.35 gap=4 g=.07 syl=2~5 pans=3; ev wood f=90~200 k=.4 gap=2.5 g=.14 pans=3; ev saw u=3,6 f=98~110 lp=400 e=.4,.3,.9,.8 d=2.2 gap=18 g=.16; room=.6,.22",
        Boat "boat" "water" "sailing ship-deck"
            "use=ocean; ev saw f=60~110 bp=800,8 lfo=3,1.2 nz=.1 e=.2,.3,.6,.3 d=.9 gap=3 g=.16 pans=3; ev noise lp=1200 e=.1,.4,0,.2 d=.5 gap=5 g=.2 pans=2; room=.3,.12",
        Fountain "fountain" "water" "garden-water"
            "wide noise bp=2500,.6 lfo=.3,.2 g=.2; ev sine sl=12 f=700~2400 d=.02 gap=.025 g=.09 pans=5; ev sine f=2500~4200 sl=7 d=.06 gap=3 g=.08 syl=2~5 pans=2; room=.35,.14",
        Dripping "dripping" "water" "leak sewer"
            "wide brown lp=200 g=.25; ev sine sl=16 f=600~1600 d=.04 gap=.9 g=.3 pans=5; ev noise bp=600,.8 e=.6,.4,.7,.8 d=2 gap=9 g=.1; room=.92,.4",
        Hearth "hearth" "cozy" "log-cabin winter-cabin"
            "use=fire; wide pink bp=350,1.4 lfo=.1,1 g=.18; ev wood f=200~500 k=.06 gap=2.2 g=.12; room=.4,.16",
        Cafe "cafe" "urban" "coffee-shop coffeehouse"
            "wide pink bp=500,.7 lfo=.4,.4 g=.3; ev saw vowel=a f=110~260 lp=1400 e=.04,.1,.5,.08 d=.14 gap=.3 g=.05 syl=3~9 step=1 pans=5; ev glass k=.25 f=2000~3800 gap=1.7 g=.07 pans=4; ev noise hp=2000 e=.3,.4,.6,.3 d=1.4 gap=11 g=.08; room=.45,.2",
        Restaurant "restaurant" "urban" "dining"
            "use=cafe; ev metal k=.15 f=1800~3200 gap=1.1 g=.04 pans=4; ev saw vowel=o f=100~220 lp=1200 d=.12 gap=.2 g=.05 syl=3~8 pans=5; room=.55,.24",
        Tavern "tavern" "cozy" "inn pub bar"
            "use=fire; wide pink bp=420,.8 lfo=.5,.5 g=.28; ev saw vowel=a f=100~220 lp=1300 d=.16 gap=.25 g=.06 syl=3~8 step=1 pans=5; ev wood f=130~300 k=.18 gap=2 g=.14 pans=4; ev glass k=.4 f=1400~2400 gap=3.5 g=.07 pans=3; ev saw vowel=a u=5,500 f=180~260 e=.05,.3,.6,.3 d=.9 gap=9 g=.07; room=.6,.24",
        Library "library" "urban" "quiet-room study-hall"
            "wide brown lp=180 g=.3; ev noise hp=3000 e=.03,.15,0,.05 d=.2 gap=4 g=.12 pans=4; ev wood f=200~400 k=.1 gap=8 g=.07 pans=3; ev wood f=1600 k=.02 gap=1 g=.03; room=.7,.25",
        Office "office" "urban" "workplace keyboard-room"
            "wide brown lp=250 g=.3; wide noise lp=1500 g=.04; ev noise hp=2800 d=.012 gap=.09 g=.08 pans=4; ev sine f=900~1100 d=.09 gap=14 g=.07 syl=2 step=4; ev wood f=300~600 k=.07 gap=3 g=.08 pans=3; room=.35,.14",
        Market "market" "urban" "bazaar crowd-market"
            "wide pink bp=650,.6 lfo=.3,.5 g=.3; ev saw vowel=a f=120~320 lp=1800 d=.18 gap=.14 g=.07 syl=2~7 step=2 pans=6; ev wood f=200~700 k=.1 gap=1 g=.09 pans=4; ev metal k=.3 f=900~2000 gap=3 g=.05 pans=3; room=.5,.18",
        Crowd "crowd" "urban" "audience stadium"
            "wide pink vowel=a u=7,900 lfo=.3,.3 g=.3; wide pink bp=900,.6 lfo=.45,.6 g=.3; ev saw vowel=o f=150~350 u=3,200 e=.2,.4,.6,.4 d=1 gap=2.5 g=.08 pans=4; ev clap k=.07 f=190 gap=.6 g=.04 syl=4~12 pans=5; room=.8,.32",
        Subway "subway" "urban" "metro underground-train"
            "wide brown lp=180 lfo=.09,.6 g=.55; ev brown lp=900 trem=9,.6 e=1.5,1,.7,2 f=80 d=3.5 gap=12 g=.8; ev saw f=1800~2600 bp=2400,6 e=.4,.5,.4,.6 d=1.2 gap=14 g=.04; ev chime k=1.5 f=780 gap=16 g=.1 syl=2 step=-4; room=.85,.3",
        TrainRide "train-ride" "urban" "railway carriage"
            "wide brown lp=260 lfo=.1,.3 g=.5; beat noise lp=900 d=.06 every=1.1 offs=0,.16,.55,.71 g=.4; wide noise bp=1800,1 lfo=.2,.5 g=.05; ev saw u=3,7 f=277~330 lp=1600 e=.1,.2,.9,.4 d=1.4 gap=20 g=.09; room=.35,.14",
        Airport "airport" "urban" "terminal departures"
            "use=office; wide brown lp=300 g=.3; ev chime k=1.2 f=660 gap=13 g=.12 syl=3 step=4; ev saw vowel=o f=180~260 lp=1200 d=.2 gap=11 g=.07 syl=5~9 step=1; room=.85,.34",
        Airplane "airplane" "urban" "cabin flight"
            "wide brown lp=380 g=.7; wide noise bp=1100,.5 lfo=.05,.2 g=.14; wide sine f=96 lp=400 g=.08; ev chime k=1 f=750 gap=17 g=.08 syl=2 step=-5; room=.2,.08",
        Construction "construction" "urban" "building-site"
            "use=city; ev metal k=.3 f=300~900 gap=.6 g=.12 syl=2~5 pans=3; ev saw f=90~140 dr=5 trem=33,.9 lp=2500 e=.05,.2,.9,.2 d=1.4 gap=5 g=.12; ev impact k=.4 f=55 gap=2.5 g=.2; room=.45,.16",
        FactoryFloor "factory-floor" "machine" "industry machinery"
            "wide brown lp=350 lfo=.13,.3 g=.45; beat impact k=.3 f=55 every=1.2 offs=0 g=.3; beat noise hp=2500 d=.18 every=1.2 offs=.6 g=.14; beat metal k=.15 f=520 every=.6 offs=0,.3 g=.09; wide saw f=60 lp=300 g=.12; room=.75,.26",
        ServerRoom "server-room" "machine" "datacenter fans computer-room"
            "wide noise bp=1400,.5 g=.14; wide brown lp=320 g=.5; wide sine f=120 lp=600 g=.05; ev sine f=1800~2600 d=.04 gap=1.5 g=.04 syl=1~4 pans=4; room=.3,.1",
        EngineRoom "engine-room" "machine" "boiler-room ship-engine"
            "wide brown lp=220 lfo=.6,.4 g=.65; beat kick k=.25 f=45 every=.5 offs=0 g=.3; ev noise hp=2000 e=.1,.6,.3,.4 d=1.2 gap=5 g=.12 pans=3; ev metal k=.5 f=250~600 gap=4 g=.08 pans=4; room=.6,.2",
        Lab "lab" "scifi" "laboratory science"
            "wide brown lp=250 g=.3; ev sine sl=12 f=300~900 d=.05 gap=.35 g=.09 syl=1~5 step=2 pans=4; ev square lp=3000 f=900~2400 d=.04 gap=3 g=.05 syl=2~6 step=3 pans=3; ev noise hp=3000 e=.2,.3,.4,.3 d=.9 gap=7 g=.08; wide saw f=100 lp=500 g=.04; room=.5,.2",
        Starship "starship" "scifi" "bridge spaceship-interior"
            "wide brown lp=200 g=.6; wide saw f=55 lp=260 lfo=.08,.6 g=.14; ev sine f=1000~2200 d=.07 gap=2 g=.07 syl=1~4 step=5 pans=4; ev noise bp=1500,2 sweep=2 e=.4,.3,.5,.4 d=1.2 gap=9 g=.1 pans=2; room=.55,.22",
        Reactor "reactor" "scifi" "power-core"
            "wide saw f=41 lp=300 lfo=1.4,1 g=.3; wide sine f=82 g=.15; wide pink bp=600,5 lfo=.35,1.5 g=.14; ev noise hp=2500 d=.015 gap=.7 g=.12 syl=2~9 pans=4; room=.7,.28",
        AlienPlanet "alien-planet" "scifi" "exoplanet otherworld"
            "wide pink bp=420,3 lfo=.06,2 g=.25; pad saw u=5,30 lp=500,3 lfo=.09,1.5 notes=0,6,13 o=2 g=.1; ev sine fm=1.41,3 vib=6,3 f=300~1800 sl=-9 e=.1,.3,.6,.4 d=.5 gap=2 g=.08 syl=1~4 step=-2 pans=4; ev square vowel=i ring=.5 f=200~600 d=.09 gap=4 g=.07 syl=4~9 step=1 pans=3; room=.85,.4",
        Cyberpunk "cyberpunk" "scifi" "neon-city dystopia"
            "use=rain; wide brown lp=300 g=.35; pad saw u=3,14 lp=600 lfo=.08,1 notes=0,7 o=2 g=.1; ev square lp=2500 f=300~900 d=.05 gap=1.4 g=.06 syl=2~7 step=4 pans=4; ev saw u=2,20 f=70~140 sl=9 lp=900 e=1,.8,.4,1 d=2.5 gap=6 g=.14 pans=2; ev saw vowel=a ring=.5 f=200~300 d=.18 gap=9 g=.05 syl=4~8; room=.75,.28",
        Vacuum "vacuum" "scifi" "spacewalk helmet"
            "wide brown lp=140 g=.5; beat pink bp=900,1 e=.9,.8,.2,.5 d=1.9 every=4.2 offs=0 g=.16; beat pink bp=600,1 e=.7,1,.1,.5 d=1.6 every=4.2 offs=2.1 g=.12; ev sine f=1400 d=.06 gap=3.5 g=.05 syl=2; room=.3,.12",
        Dungeon "dungeon" "underground" "prison catacombs-dungeon"
            "use=cave; wide brown lp=170 g=.45; ev metal k=.12 f=900~1700 gap=5 g=.07 syl=4~10 pans=4; ev saw vowel=o f=90~160 sl=-4 e=.4,.3,.7,.6 d=1.4 gap=12 g=.07 pans=2; ev impact k=1.2 f=40 gap=15 g=.16; room=.95,.42",
        Mine "mine" "underground" "quarry pickaxe"
            "use=cave; ev metal k=.35 f=600~900 gap=1.8 g=.1 syl=1~4 pans=3; ev noise lp=1500 d=.05 gap=4 g=.14 syl=3~9 pans=4; room=.9,.36",
        Crypt "crypt" "underground" "tomb mausoleum graveyard"
            "wide brown lp=130 g=.4; wide pink bp=380,4 lfo=.07,1 g=.14; pad sine vib=2,.3 notes=0,1,7 o=2 g=.08; ev sine vowel=o f=200~420 sl=-5 e=1,.5,.6,1.2 d=2.5 gap=8 g=.08 pans=4; ev wood f=150~500 k=.07 gap=4 g=.08 pans=3; room=.98,.5",
        Volcano "volcano" "underground" "lava magma"
            "wide brown lp=260 lfo=.12,1 g=.8; wide pink lp=900 lfo=.5,.8 g=.18; ev sine sl=9 fm=.5,2 f=60~180 d=.18 gap=.6 g=.2 syl=1~3 pans=4; ev noise hp=2500 e=.02,.6,.1,.3 d=.9 gap=4 g=.14 pans=3; ev boom k=1.6 f=32 gap=9 g=.5; room=.75,.26",
        Temple "temple" "mood" "shrine monastery"
            "wide pink bp=600,1 lfo=.06,.5 g=.1; pad saw u=5,10 vowel=o notes=0,7 o=2 g=.12; ev bowl k=7 f=200~520 gap=6 g=.14 pans=3; ev wood f=700 k=.1 gap=4 g=.09 syl=1~3; room=.96,.48",
        Church "church" "mood" "cathedral"
            "wide brown lp=200 g=.2; pad organ notes=0,7,12,16 o=2 g=.07; ev bell k=6 f=220~330 gap=11 g=.1; ev wood f=150~400 k=.15 gap=7 g=.08 pans=4; room=.98,.52",
        Haunted "haunted" "mood" "spooky ghost-house horror-ambience"
            "wide pink bp=420,5 lfo=.08,1.6 g=.2; pad saw u=5,25 lp=500 lfo=.05,1.2 notes=0,1,6 o=2 g=.06; ev saw f=60~120 bp=900,9 lfo=2,1.5 e=.3,.3,.6,.4 d=1.2 gap=6 g=.14 pans=3; ev kalimba k=2 f=600~1200 gap=3 g=.06 syl=1~4 step=-1 pans=2; ev sine vowel=u f=250~500 sl=-6 e=1,.5,.5,1 d=2.2 gap=10 g=.09 pans=4; ev wood f=80~250 k=.2 gap=7 g=.14 syl=1~3; room=.95,.45",
        Battlefield "battlefield" "mood" "war-zone warfare combat-ambience"
            "use=wind; wide brown lp=200 lfo=.3,.8 g=.4; ev noise lp=2500 sweep=-3 e=.002,.2,0,.05 d=.25 gap=1.2 g=.18 syl=1~6 pans=5; ev boom k=1.4 f=35~55 gap=3.5 g=.45 pans=3; ev metal k=.4 f=800~1800 gap=1.6 g=.08 syl=1~3 pans=4; ev saw vowel=a u=7,400 f=180~320 nz=.2 e=.15,.4,.6,.4 d=1.2 gap=4 g=.1 pans=3; beat taiko k=.8 f=60 every=1.2 offs=0,.4,.6 g=.14; ev saw u=4,10 f=147 lp=900 e=.3,.3,.8,.5 d=1.8 gap=14 g=.1; room=.8,.26",
        Siege "siege" "mood" "castle-attack"
            "use=battlefield; ev impact k=1.5 f=38 gap=5 g=.45; ev wood f=60~300 k=.2 gap=.7 g=.14 syl=2~5 pans=4; wide pink lp=1500 lfo=.6,.8 g=.14",
        Tension "tension" "mood" "suspense-bed"
            "pad saw u=5,9 lp=600,2 lfo=.09,1.4 notes=0,1 o=2 g=.18; pad saw u=3,6 trem=8,.6 lp=2400 notes=0,1 o=5 g=.03; beat kick k=.35 f=42 every=1.4 offs=0,.3 g=.3; ev noise bp=2500,8 sweep=2 e=1.5,.3,.3,.8 d=2.2 gap=6 g=.08 pans=2; room=.85,.35",
        Ethereal "ethereal" "mood" "heavenly angelic"
            "pad saw u=6,12 vowel=a notes=0,7,12,16,19 o=3 g=.09; wide pink bp=3000,1.5 lfo=.07,1.2 g=.06; ev glass k=2.5 f=1200~3600 gap=.9 g=.06 pans=6; room=.98,.55",
        Meditation "meditation" "mood" "zen calm-bed"
            "pad sine u=3,4 notes=0,7,12 o=2 g=.2; wide pink lp=500 lfo=.06,.6 g=.14; ev bowl k=9 f=220~440 gap=7 g=.16 pans=3; ev chime k=4 f=800~1400 gap=9 g=.05 pans=2; room=.97,.5",
        BrownNoise "brown-noise" "noise" "focus sleep-noise"
            "wide brown lp=900 g=.6",
        PinkNoise "pink-noise" "noise" "soothing"
            "wide pink lp=12000 g=.4",
        WhiteNoise "white-noise" "noise" "masking static-noise"
            "wide noise lp=16000 g=.3",
        Fan "fan" "noise" "air-conditioner hum-fan"
            "wide brown lp=450 trem=19,.12 g=.6; wide noise bp=800,.6 trem=19,.18 g=.12; wide sine f=88 lp=300 g=.06",
    }
}

struct Scene {
    rng: fastrand::Rng,
    seconds: f64,
    brightness: f64,
    tracks: Vec<Track>,
}

impl Scene {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.rng.f64() * (hi - lo)
    }

    /// A sustained layer for the whole scene, faded in and out.
    fn bed(&mut self, pitch: &str, gain: f64, pan: f64, shape: Instrument) {
        let fade = (self.seconds / 4.0).min(1.5);
        self.tracks.push(Track {
            instrument: Instrument {
                attack: fade,
                decay: 0.0,
                sustain: 1.0,
                release: fade,
                ..shape
            },
            notes: format!("{pitch}:{:.3}", (self.seconds - fade).max(0.1)),
            gain,
            pan,
            ..Track::default()
        });
    }

    fn noise(
        &mut self,
        wave: Wave,
        kind: FilterKind,
        cutoff: f64,
        q: f64,
        lfo: (f64, f64),
    ) -> Instrument {
        let cutoff = (cutoff * self.range(0.8, 1.2) * self.brightness).clamp(30.0, 16_000.0);
        let rate = lfo.0 * self.range(0.6, 1.5);
        Instrument {
            wave,
            filter: Some(Filter {
                kind,
                cutoff,
                q,
                lfo_rate: rate,
                lfo_depth: lfo.1,
                ..Filter::default()
            }),
            ..Instrument::default()
        }
    }

    /// Events separated by random gaps averaging `gap` seconds. Each is a list
    /// of (frequency, seconds) syllables.
    fn events(
        &mut self,
        gap: f64,
        gain: f64,
        pan: f64,
        shape: Instrument,
        mut event: impl FnMut(&mut fastrand::Rng) -> Vec<(f64, f64)>,
    ) {
        let mut notes = Vec::new();
        let mut t = 0.0;
        loop {
            let wait = 0.01 + gap * -(1.0 - self.rng.f64()).ln();
            let syllables = event(&mut self.rng);
            let length: f64 = syllables.iter().map(|s| s.1).sum();
            t += wait + length;
            if t >= self.seconds {
                break;
            }
            notes.push(format!("r:{wait:.3}"));
            let velocity = 0.2 + 0.8 * self.rng.f64().powi(2);
            for (hz, seconds) in syllables {
                notes.push(format!("{hz:.0}hz:{seconds:.3}@{velocity:.2}"));
            }
        }
        if notes.is_empty() {
            return;
        }
        self.tracks.push(Track {
            instrument: shape,
            notes: notes.join(" "),
            gain,
            pan,
            ..Track::default()
        });
    }

    /// A pair of decorrelated beds, one on each side.
    fn wide(
        &mut self,
        gain: f64,
        wave: Wave,
        kind: FilterKind,
        cutoff: f64,
        q: f64,
        lfo: (f64, f64),
    ) {
        for pan in [-0.75, 0.75] {
            let shape = self.noise(wave, kind, cutoff, q, lfo);
            self.bed("100hz", gain, pan, shape);
        }
    }
}

/// A short percussive blip.
fn blip(wave: Wave, decay: f64) -> Instrument {
    Instrument {
        wave,
        attack: 0.001,
        decay,
        sustain: 0.0,
        release: 0.01,
        ..Instrument::default()
    }
}

fn hiss_blip(cutoff: f64, decay: f64) -> Instrument {
    Instrument {
        filter: Some(Filter {
            kind: FilterKind::High,
            cutoff,
            ..Filter::default()
        }),
        ..blip(Wave::Noise, decay)
    }
}

/// Adds a scene written as layers: `wide` and `pad` are beds, `ev` scattered
/// events, `beat` regular ones, `use=` another scene.
fn layers(s: &mut Scene, text: &str, mood: Mood, key: Key) -> Option<Reverb> {
    let mut reverb = None;
    for part in text.split(';').map(str::trim) {
        if let Some(v) = part.strip_prefix("room=") {
            let v: Vec<f64> = v.split(',').map(|n| spec::number(n, || 0.5)).collect();
            reverb = Some(Reverb {
                room: v[0],
                mix: v[1],
                damp: 0.5,
            });
            continue;
        }
        if let Some(name) = part.strip_prefix("use=") {
            if let Some(&other) = Kind::value_variants().iter().find(|k| k.name() == name) {
                reverb = build(s, other, mood, key);
            }
            continue;
        }
        let Some((form, rest)) = part.split_once(' ') else {
            continue;
        };
        let roll = |s: &mut Scene, key: &str, default: &str| {
            let value = spec::get(rest, key).unwrap_or(default);
            spec::number(value, || s.rng.f64())
        };
        let gain = roll(s, "g", "0.2");
        let mut shape = from_spec(rest, &mut || s.rng.f64());
        if let Some(f) = &mut shape.filter {
            f.cutoff = (f.cutoff * s.brightness).clamp(30.0, 16_000.0);
            f.lfo_rate *= s.range(0.7, 1.4);
        }
        match form {
            "wide" => {
                // Two beds a little apart in tone sound wider than one.
                for pan in [-0.7, 0.7] {
                    let mut side = shape.clone();
                    if let Some(f) = &mut side.filter {
                        f.cutoff = (f.cutoff * s.range(0.85, 1.15)).clamp(30.0, 16_000.0);
                    }
                    let hz = roll(s, "f", "100");
                    s.bed(&format!("{hz:.1}hz"), gain, pan, side);
                }
            }
            "pad" => {
                let octave = roll(s, "o", "2") as i32;
                let notes = spec::get(rest, "notes").unwrap_or("0,7");
                for (i, semitones) in notes.split(',').enumerate() {
                    let note = key.midi(0, octave) + semitones.parse::<i32>().unwrap_or(0);
                    let pan = if i % 2 == 0 { -0.35 } else { 0.35 };
                    s.bed(&note_name(note), gain, pan, shape.clone());
                }
            }
            _ => {
                if spec::get(rest, "e").is_none() && spec::get(rest, "k").is_none() {
                    let seconds = roll(s, "d", "0.1");
                    (shape.attack, shape.decay, shape.sustain) = (0.003, seconds, 0.0);
                    shape.release = 0.02;
                }
                let struck = matches!(shape.wave, Wave::Modal | Wave::Pluck | Wave::Drum);
                let held = if struck { "0.1" } else { "d" };
                let seconds = if held == "d" {
                    spec::get(rest, "d").unwrap_or("0.1")
                } else {
                    held
                };
                let pitch = spec::get(rest, "f").unwrap_or("200");
                if form == "beat" {
                    beat(s, rest, shape, gain, pitch, seconds);
                } else {
                    scatter(s, rest, &shape, gain, pitch, seconds);
                }
            }
        }
    }
    reverb
}

/// Random events at a few places across the stereo field.
fn scatter(s: &mut Scene, rest: &str, shape: &Instrument, gain: f64, pitch: &str, seconds: &str) {
    let pans: usize = spec::get(rest, "pans")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let gap: f64 = spec::get(rest, "gap").map_or(2.0, |v| spec::number(v, || 0.5));
    let step: f64 = spec::get(rest, "step").map_or(0.0, |v| spec::number(v, || 0.5));
    let syllables = spec::get(rest, "syl").unwrap_or("1");
    for _ in 0..pans {
        let pan = s.range(-0.85, 0.85);
        // Each place gets an equal share of the events.
        let spread = gap * pans as f64 * s.range(0.8, 1.2);
        s.events(spread, gain, pan, shape.clone(), |r| {
            let base = spec::number(pitch, || r.f64());
            let count = spec::number(syllables, || r.f64()).round().max(1.0) as usize;
            let length = spec::number(seconds, || r.f64()).max(0.005);
            (0..count)
                .map(|i| {
                    let bend = step * i as f64 + r.f64() - 0.5;
                    let hz = (base * 2f64.powf(bend / 12.0)).clamp(20.0, 15_000.0);
                    (hz, length)
                })
                .collect()
        });
    }
}

/// Events that repeat every `every` seconds at the offsets `offs`.
fn beat(s: &mut Scene, rest: &str, shape: Instrument, gain: f64, pitch: &str, seconds: &str) {
    let every = spec::get(rest, "every")
        .map_or(1.0, |v| spec::number(v, || s.rng.f64()))
        .max(0.1);
    let offsets: Vec<f64> = spec::get(rest, "offs")
        .unwrap_or("0")
        .split(',')
        .filter_map(|v| v.parse().ok())
        .collect();
    let hz = spec::number(pitch, || s.rng.f64());
    let length = spec::number(seconds, || s.rng.f64()).max(0.005);
    let mut notes = Vec::new();
    let mut now = 0.0;
    let mut cycle = 0.0;
    while cycle + every <= s.seconds {
        for &offset in &offsets {
            let at = cycle + offset;
            if at > now {
                notes.push(format!("r:{:.3}", at - now));
                now = at;
            }
            notes.push(format!("{hz:.1}hz:{length:.3}"));
            now += length;
        }
        cycle += every;
    }
    if !notes.is_empty() {
        s.tracks.push(Track {
            instrument: shape,
            notes: notes.join(" "),
            gain,
            ..Track::default()
        });
    }
}

fn rain(s: &mut Scene, heavy: f64) {
    use FilterKind::{Band, Low};
    s.wide(0.55 * heavy, Wave::Pink, Band, 2400.0, 0.35, (0.13, 0.2));
    s.wide(0.5, Wave::Brown, Low, 500.0, 0.7, (0.07, 0.3));
    for pan in [-0.8, -0.2, 0.3, 0.85] {
        let gap = s.range(0.03, 0.07) / heavy;
        let drops = Instrument {
            slide: 7.0,
            ..blip(Wave::Sine, 0.012)
        };
        s.events(gap, 0.16, pan, drops, |r| {
            vec![(900.0 + 3600.0 * r.f64(), 0.012)]
        });
    }
}

/// Far-off rolls of thunder.
fn thunder(s: &mut Scene) {
    let rumble = Instrument {
        attack: 0.15,
        decay: 2.5,
        sustain: 0.0,
        release: 0.8,
        tremolo_rate: 3.7,
        tremolo_depth: 0.6,
        send: 1.5,
        filter: Some(Filter {
            cutoff: 260.0,
            sweep: -1.0,
            ..Filter::default()
        }),
        ..Instrument {
            wave: Wave::Brown,
            ..Instrument::default()
        }
    };
    let gap = (s.seconds / 4.0).clamp(2.0, 14.0);
    s.events(gap, 1.6, 0.2, rumble, |r| {
        vec![(100.0, 1.5 + 2.0 * r.f64())]
    });
}

fn birds(s: &mut Scene) {
    // Each bird has its own register, phrase shape and place in the stereo field.
    for _ in 0..4 {
        let base = s.range(1900.0, 4800.0);
        let syllable = s.range(0.045, 0.14);
        let count = s.rng.usize(2..7);
        let bird = Instrument {
            attack: 0.01,
            decay: syllable,
            sustain: 0.2,
            release: 0.02,
            slide: s.range(-8.0, 9.0),
            vibrato_rate: s.range(18.0, 45.0),
            vibrato_depth: s.range(0.2, 2.0),
            send: 1.4,
            ..Instrument::default()
        };
        let gap = s.range(1.8, 5.0);
        let pan = s.range(-0.85, 0.85);
        let gain = s.range(0.08, 0.2);
        let steps: Vec<f64> = (0..count).map(|_| s.range(0.82, 1.25)).collect();
        s.events(gap, gain, pan, bird, |r| {
            let drift = 0.97 + 0.06 * r.f64();
            steps
                .iter()
                .map(|step| (base * step * drift, syllable))
                .collect()
        });
    }
}

fn crickets(s: &mut Scene) {
    for pan in [-0.7, 0.1, 0.65] {
        let base = s.range(3900.0, 5200.0);
        let cricket = Instrument {
            attack: 0.004,
            decay: 0.0,
            sustain: 1.0,
            release: 0.008,
            tremolo_rate: s.range(38.0, 60.0),
            tremolo_depth: 1.0,
            ..Instrument::default()
        };
        let gap = s.range(0.25, 0.8);
        let gain = s.range(0.04, 0.1);
        s.events(gap, gain, pan, cricket, |_| vec![(base, 0.16)]);
    }
}

#[allow(clippy::too_many_lines)]
fn build(s: &mut Scene, kind: Kind, mood: Mood, seed_key: Key) -> Option<Reverb> {
    use FilterKind::{Band, High, Low};
    let room = |room, mix| {
        Some(Reverb {
            room,
            mix,
            damp: 0.5,
        })
    };
    match kind {
        Kind::Rain => {
            rain(s, 1.0);
            room(0.35, 0.12)
        }
        Kind::Storm => {
            rain(s, 1.6);
            s.wide(0.35, Wave::Pink, Band, 420.0, 2.0, (0.12, 1.2));
            thunder(s);
            room(0.8, 0.2)
        }
        Kind::Wind => {
            s.wide(1.0, Wave::Pink, Band, 480.0, 2.4, (0.11, 1.2));
            s.wide(0.35, Wave::Noise, Band, 1500.0, 7.0, (0.07, 0.8));
            s.wide(0.4, Wave::Brown, Low, 250.0, 0.7, (0.05, 0.5));
            room(0.5, 0.15)
        }
        Kind::Ocean => {
            for pan in [-0.6, 0.6] {
                let rate = s.range(0.085, 0.14);
                let swell = Instrument {
                    tremolo_rate: rate,
                    tremolo_depth: 0.85,
                    ..s.noise(Wave::Pink, Low, 1100.0, 0.6, (rate, 1.3))
                };
                s.bed("100hz", 1.0, pan, swell);
                let foam = Instrument {
                    tremolo_rate: rate,
                    tremolo_depth: 0.97,
                    ..s.noise(Wave::Noise, High, 3500.0, 0.7, (rate, 0.6))
                };
                s.bed("100hz", 0.12, -pan, foam);
            }
            s.wide(0.45, Wave::Brown, Low, 220.0, 0.7, (0.08, 0.4));
            room(0.5, 0.14)
        }
        Kind::Stream => {
            s.wide(0.35, Wave::Pink, Band, 1300.0, 0.6, (0.3, 0.3));
            for pan in [-0.7, -0.25, 0.3, 0.75] {
                let bubbles = Instrument {
                    slide: s.range(6.0, 14.0),
                    ..blip(Wave::Sine, 0.035)
                };
                s.events(0.045, 0.13, pan, bubbles, |r| {
                    vec![(350.0 * 4f64.powf(r.f64()), 0.03)]
                });
            }
            room(0.3, 0.1)
        }
        Kind::Fire => {
            let rumble = Instrument {
                tremolo_rate: s.range(2.4, 4.0),
                tremolo_depth: 0.4,
                ..s.noise(Wave::Brown, Low, 420.0, 0.7, (0.7, 0.5))
            };
            s.bed("100hz", 1.0, 0.0, rumble);
            s.wide(0.07, Wave::Pink, Band, 1800.0, 0.6, (1.3, 0.6));
            for (pan, gap) in [(-0.45, 0.11), (0.5, 0.19), (0.1, 0.5)] {
                let crackle = hiss_blip(s.range(1200.0, 3000.0), 0.008);
                s.events(gap, 0.7, pan, crackle, |_| vec![(100.0, 0.008)]);
            }
            s.events(2.5, 0.8, -0.1, hiss_blip(600.0, 0.05), |_| {
                vec![(100.0, 0.05)]
            });
            room(0.25, 0.1)
        }
        Kind::Forest => {
            s.wide(0.18, Wave::Pink, Band, 900.0, 0.8, (0.09, 0.8));
            s.wide(0.05, Wave::Noise, High, 5500.0, 0.7, (0.14, 0.4));
            birds(s);
            room(0.65, 0.22)
        }
        Kind::Night => {
            s.wide(0.25, Wave::Brown, Low, 380.0, 0.7, (0.05, 0.4));
            crickets(s);
            // An owl now and then.
            let owl = Instrument {
                attack: 0.08,
                decay: 0.2,
                sustain: 0.6,
                release: 0.2,
                breath: 0.15,
                send: 1.6,
                vibrato_rate: 6.0,
                vibrato_depth: 0.2,
                ..Instrument::default()
            };
            let gap = (s.seconds / 3.0).clamp(3.0, 12.0);
            s.events(gap, 0.25, -0.4, owl, |r| {
                let hz = 340.0 + 60.0 * r.f64();
                vec![(hz, 0.28), (hz * 0.94, 0.55)]
            });
            room(0.8, 0.24)
        }
        Kind::Cave => {
            s.wide(0.3, Wave::Brown, Low, 260.0, 1.4, (0.04, 0.6));
            for pan in [-0.8, -0.15, 0.55] {
                let drop = Instrument {
                    slide: s.range(9.0, 16.0),
                    send: 1.8,
                    ..blip(Wave::Sine, 0.07)
                };
                let gap = s.range(0.9, 2.8);
                s.events(gap, 0.45, pan, drop, |r| {
                    vec![(600.0 + 900.0 * r.f64(), 0.06)]
                });
            }
            room(1.0, 0.45)
        }
        Kind::City => {
            s.wide(0.7, Wave::Brown, Low, 420.0, 0.7, (0.09, 0.5));
            s.wide(0.12, Wave::Pink, Band, 1100.0, 0.5, (0.17, 0.7));
            // Cars passing: noise that swells and darkens as it leaves.
            for pan in [-0.6, 0.6] {
                let car = Instrument {
                    wave: Wave::Pink,
                    attack: 1.4,
                    decay: 0.0,
                    sustain: 1.0,
                    release: 2.0,
                    filter: Some(Filter {
                        cutoff: 1400.0,
                        sweep: -2.0,
                        ..Filter::default()
                    }),
                    ..Instrument::default()
                };
                let gap = s.range(2.5, 7.0);
                s.events(gap, 0.6, pan, car, |r| vec![(100.0, 1.4 + r.f64())]);
            }
            let horn = Instrument {
                wave: Wave::Square,
                attack: 0.02,
                decay: 0.1,
                sustain: 0.8,
                release: 0.08,
                unison: 2,
                detune: 300.0,
                send: 1.5,
                filter: Some(Filter {
                    cutoff: 1100.0,
                    ..Filter::default()
                }),
                ..Instrument::default()
            };
            let gap = (s.seconds / 2.0).clamp(4.0, 18.0);
            s.events(gap, 0.05, 0.7, horn, |r| {
                vec![(330.0 + 120.0 * r.f64(), 0.3)]
            });
            room(0.6, 0.18)
        }
        Kind::Space => {
            let root = seed_key.midi(0, 1);
            for (interval, pan) in [(0, -0.2), (7, 0.2), (19, 0.0)] {
                let pad = Instrument {
                    wave: Wave::Saw,
                    unison: 5,
                    detune: s.range(8.0, 20.0),
                    spread: 0.3,
                    ..s.noise(Wave::Saw, Low, 420.0, 2.0, (0.05, 1.1))
                };
                s.bed(&note_name(root + interval), 0.35, pan, pad);
            }
            s.wide(0.15, Wave::Pink, Band, 700.0, 4.0, (0.06, 2.0));
            let twinkle = Instrument {
                wave: Wave::Modal,
                material: Material::Glass,
                decay: 3.0,
                release: 3.0,
                send: 1.6,
                ..Instrument::default()
            };
            let tones: Vec<f64> = [0, 2, 4, 6, 8]
                .map(|d| crate::score::midi_hz(seed_key.midi(d, 5)))
                .into();
            s.events(2.2, 0.16, 0.3, twinkle, |r| {
                vec![(tones[r.usize(..tones.len())], 0.3)]
            });
            room(1.0, 0.45)
        }
        Kind::Drone => {
            let root = seed_key.midi(0, 2);
            let third = seed_key.midi(2, 3);
            let fifth = seed_key.midi(4, 2);
            for (note, pan, gain) in [
                (root, -0.3, 0.55),
                (fifth, 0.3, 0.4),
                (root + 12, -0.65, 0.32),
                (third, 0.65, 0.24),
            ] {
                let cutoff = s.range(450.0, 900.0) * s.brightness;
                let rate = s.range(0.04, 0.14);
                let pad = Instrument {
                    wave: Wave::Saw,
                    unison: 3,
                    detune: s.range(6.0, 16.0),
                    spread: 0.8,
                    chorus: 0.3,
                    filter: Some(Filter {
                        cutoff,
                        q: 1.3,
                        lfo_rate: rate,
                        lfo_depth: 0.9,
                        ..Filter::default()
                    }),
                    ..Instrument::default()
                };
                s.bed(&note_name(note), gain, pan, pad);
            }
            if mood == Mood::Tense || mood == Mood::Dark {
                let pulse = Instrument {
                    attack: 0.01,
                    decay: 0.35,
                    sustain: 0.0,
                    release: 0.05,
                    drive: 1.5,
                    ..Instrument::default()
                };
                let hz = crate::score::midi_hz(root - 12);
                s.events(0.85, 0.7, 0.0, pulse, |_| vec![(hz, 0.35)]);
            }
            room(0.88, 0.35)
        }
        _ => layers(s, kind.spec(), mood, seed_key),
    }
}

pub fn generate(kind: Kind, mood: Mood, seed: &str, seconds: f64, looped: bool) -> Score {
    mix(&[kind], mood, seed, seconds, looped)
}

/// Several scenes heard at once; the first sets the room.
pub fn mix(kinds: &[Kind], mood: Mood, seed: &str, seconds: f64, looped: bool) -> Score {
    let kind = kinds.first().copied().unwrap_or_default();
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(kind.name()));
    let character = mood.character();
    let mut modes = character.modes.clone();
    if modes.is_empty() {
        modes = vec![crate::theory::Mode::Major, crate::theory::Mode::Minor];
    }
    let key = Key {
        tonic: rng.i32(0..12),
        mode: modes[rng.usize(..modes.len())],
    };
    // A looped scene spends this much on the crossfade.
    let fade = if looped {
        (seconds / 4.0).min(3.0)
    } else {
        0.0
    };
    let mut scene = Scene {
        rng,
        seconds: seconds + fade,
        brightness: character.brightness,
        tracks: Vec::new(),
    };
    let mut reverb = build(&mut scene, kind, mood, key);
    for &extra in kinds.iter().skip(1) {
        let other = build(&mut scene, extra, mood, key);
        reverb = reverb.or(other);
    }
    if let Some(r) = &mut reverb {
        r.mix = (r.mix + character.space * 0.4).min(0.6);
    }
    Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        peak: 0.8,
        loudness: Some(-23.0),
        loop_fade: fade,
        tracks: scene.tracks,
        reverb,
        ..Score::default()
    }
}
