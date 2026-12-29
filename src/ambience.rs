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
            "wide pink bp=500,.7 lfo=.4,.4 g=.3; ev pink vowel=a bp=670,1.3 trem=5,.38 f=110~260 e=.04,.1,.5,.08 d=.14 gap=.3 g=.05 syl=3~9 step=1 pans=5; ev glass k=.25 f=2000~3800 gap=1.7 g=.07 pans=4; ev noise hp=2000 e=.3,.4,.6,.3 d=1.4 gap=11 g=.08; room=.45,.2",
        Restaurant "restaurant" "urban" "dining"
            "use=cafe; ev metal k=.15 f=1800~3200 gap=1.1 g=.04 pans=4; ev brown vowel=o bp=410,1.2 trem=4,.4 f=100~220 d=.12 gap=.2 g=.05 syl=3~8 pans=5; room=.55,.24",
        Tavern "tavern" "cozy" "inn pub bar"
            "use=fire; wide pink bp=420,.8 lfo=.5,.5 g=.28; ev pink vowel=a bp=530,.8 trem=5,.58 f=100~220 d=.16 gap=.25 g=.06 syl=3~8 step=1 pans=5; ev wood f=130~300 k=.18 gap=2 g=.14 pans=4; ev glass k=.4 f=1400~2400 gap=3.5 g=.07 pans=3; ev pink vowel=a bp=740,.85 trem=3,.7 f=180~260 e=.05,.3,.6,.3 d=.9 gap=9 g=.07; room=.6,.24",
        Library "library" "urban" "quiet-room study-hall"
            "wide brown lp=180 g=.3; ev noise hp=3000 e=.03,.15,0,.05 d=.2 gap=4 g=.12 pans=4; ev wood f=200~400 k=.1 gap=8 g=.07 pans=3; ev wood f=1600 k=.02 gap=1 g=.03; room=.7,.25",
        Office "office" "urban" "workplace keyboard-room"
            "wide brown lp=250 g=.3; wide noise lp=1500 g=.04; ev noise hp=2800 d=.012 gap=.09 g=.08 pans=4; ev sine f=900~1100 d=.09 gap=14 g=.07 syl=2 step=4; ev wood f=300~600 k=.07 gap=3 g=.08 pans=3; room=.35,.14",
        Market "market" "urban" "bazaar crowd-market"
            "wide pink bp=650,.6 lfo=.3,.5 g=.3; ev pink vowel=a bp=800,1.3 trem=6,.48 f=120~320 d=.18 gap=.14 g=.07 syl=2~7 step=2 pans=6; ev wood f=200~700 k=.1 gap=1 g=.09 pans=4; ev metal k=.3 f=900~2000 gap=3 g=.05 pans=3; room=.5,.18",
        Crowd "crowd" "urban" "audience stadium"
            "wide pink vowel=a u=7,900 lfo=.3,.3 g=.3; wide pink bp=900,.6 lfo=.45,.6 g=.3; ev brown vowel=o bp=470,.6 trem=5,.4 e=.2,.4,.6,.4 d=1 gap=2.5 g=.08 pans=4; ev clap k=.07 f=190 gap=.6 g=.04 syl=4~12 pans=5; room=.8,.32",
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
    // Layers in the same place react to the same bursts of activity.
    activity: Vec<(f64, f64)>,
    base: usize,
    tracks: Vec<Track>,
}

impl Scene {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.rng.f64() * (hi - lo)
    }

    fn activity_at(&self, time: f64) -> f64 {
        if self.activity.is_empty() {
            return 1.0;
        }
        let index = self.activity.partition_point(|&(at, _)| at <= time);
        let (start, a) = self.activity[index.saturating_sub(1)];
        let Some(&(end, b)) = self.activity.get(index) else {
            return a;
        };
        a + (b - a) * (time - start) / (end - start)
    }

    /// Keep one continuous background. Other textures can enter late,
    /// recede for several seconds, or cross the field in separate swells.
    fn bed(&mut self, pitch: &str, gain: f64, pan: f64, mut shape: Instrument) {
        let anchor =
            self.tracks.len() == self.base || self.activity.is_empty() || self.seconds < 1.0;
        let pan = if anchor && !self.activity.is_empty() {
            pan * 0.42
        } else {
            pan
        };
        let fade = (self.seconds / 4.0).min(1.5);
        let mut start = 0.;
        let mut notes = Vec::new();
        if anchor {
            shape.attack = if self.activity.is_empty() {
                fade
            } else {
                self.range(0.05, 1.0) * fade
            };
            shape.release = fade;
            notes.push(format!("{pitch}:{:.3}", (self.seconds - fade).max(0.1)));
        } else {
            let span = self.range(2.5, 14.0).min(self.seconds);
            start = self.range(0., 0.45 * span);
            shape.attack = self.range(0.1, 0.38) * span;
            shape.release = self.range(0.15, 0.48) * span;
            let mut at = start;
            while at + shape.release + 0.05 < self.seconds {
                let level = (self.activity_at(at) * self.range(0.65, 1.0)).clamp(0.16, 1.);
                let gate = self.range(0.48, 1.2) * span;
                let gate = gate.min(self.seconds - at - shape.release);
                notes.push(format!("{pitch}:{gate:.4}@{level:.3}"));
                at += gate;
                let pause = self.range(0.0, 0.7) * span;
                if at + pause + shape.release + 0.05 >= self.seconds {
                    break;
                }
                if pause > 0.001 {
                    notes.push(format!("r:{pause:.4}"));
                    at += pause;
                }
            }
        }
        if notes.is_empty() {
            return;
        }
        if !self.activity.is_empty() {
            if let Some(f) = &mut shape.filter {
                f.cutoff = (f.cutoff * self.range(0.72, 1.38)).clamp(30., 16000.);
                f.sweep += self.range(-0.8, 0.8);
            }
        }
        shape.decay = 0.;
        shape.sustain = 1.;
        self.tracks.push(Track {
            instrument: shape,
            notes: notes.join(" "),
            start,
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
            let activity = self.activity_at(t);
            let wait = 0.01 + gap * -(1.0 - self.rng.f64()).ln() / activity.clamp(0.25, 1.35);
            let syllables = event(&mut self.rng);
            let length: f64 = syllables.iter().map(|s| s.1).sum();
            t += wait + length;
            if t >= self.seconds {
                break;
            }
            notes.push(format!("r:{wait:.6}"));
            let velocity = ((0.28 + 0.72 * self.rng.f64().powi(2)) * activity.sqrt()).min(1.0);
            for (hz, seconds) in syllables {
                notes.push(format!("{hz:.0}hz:{seconds:.6}@{velocity:.2}"));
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

/// A foreground sound with an onset, a resonant response or a moving tail.
/// The parts share timing, direction and distance, unlike scattered events.
#[derive(Clone, Copy)]
struct Part(&'static str, f64, f64, f64);

#[rustfmt::skip]
fn details(kind: Kind, alternate: bool) -> Option<(f64, f64, Part, Part)> {
    use Kind::*;
    // Instrument, frequency, gate and gain. A scene can have different
    // surfaces or inhabitants on different visits.
    Some(match kind {
        Rain if alternate => (3.,0.04,Part("metal k=.16 lp=2200",520.,0.03,0.14),Part("sine sl=10 e=.002,.04,0,.03",860.,0.06,0.14)),
        Rain | Drizzle => (4.,0.15,Part("noise bp=2300,1.4 e=.005,.08,0,.05",100.,0.1,0.42),Part("wood k=.14",740.,0.08,0.22)),
        Storm if alternate => (10.,0.81,Part("brown lp=95 trem=3,.55 e=.51,.45,.78,1.5",70.,2.8,1.2),Part("pink lp=590 sweep=-2.5 e=.03,.48,.5,.8",90.,1.21,0.89)),
        Storm | ThunderDistant => (13.,0.23,Part("pink lp=1350 sweep=-3 e=.004,.35,.08,.4",70.,0.5,0.85),Part("brown lp=165 trem=5,.56 e=.21,.55,.42,1.2",60.,1.7,1.35)),
        Downpour => (6.,0.52,Part("noise bp=2400,.6 sweep=1 e=.15,.4,.8,.4",100.,1.4,0.56),Part("pink hp=2500 e=.1,.6,.4,.7",100.,1.5,0.29)),
        Wind if alternate => (8.,0.35,Part("pink bp=230,4 sweep=2 e=.35,.4,.65,.8",90.,1.8,0.75),Part("wood k=.32",155.,0.09,0.2)),
        Wind | Gale | Mountain => (7.,0.48,Part("brown bp=280,2 sweep=1.7 e=.45,.5,.9,1",80.,2.1,0.92),Part("sine sl=-4 vib=3,.4 breath=.55 e=.62,.5,.5,.7",520.,1.6,0.12)),
        Blizzard | WinterNight => (6.,0.32,Part("noise bp=5700,2 sweep=-1 e=.25,.4,.7,.6",100.,1.45,0.31),Part("pink bp=1250,6 sweep=-2 e=.3,.3,.6,.75",100.,1.8,0.3)),
        Snow => (9.,0.18,Part("pink hp=2500 e=.025,.16,0,.08",90.,0.22,0.13),Part("brown lp=650 e=.01,.1,0,.07",75.,0.15,0.18)),
        Ocean if alternate => (6.,0.25,Part("brown lp=550 sweep=-1 e=.08,.48,.32,.75",75.,1.2,1.1),Part("noise hp=1750 sweep=1.4 e=.12,.6,.42,.65",100.,1.55,0.21)),
        Ocean | Harbor => (8.,0.43,Part("pink bp=740,.6 sweep=1.5 e=.28,.3,.68,.75",80.,1.7,0.85),Part("pink hp=2600 e=.07,.45,.25,1",100.,1.7,0.32)),
        Stream if alternate => (2.,0.082,Part("sine fm=1.42,1.4,.022 sl=9 e=.002,.04,0,.025",790.,0.042,0.13),Part("sine sl=15 e=.001,.07,0,.021",620.,0.073,0.12)),
        Stream | Waterfall => (3.,0.09,Part("pink bp=980,.7 e=.03,.22,.3,.15",100.,0.33,0.38),Part("sine sl=17 fm=1.3,2,.04 e=.003,.08,0,.04",330.,0.085,0.12)),
        Fire if alternate => (8.,0.18,Part("brown lp=850 sweep=-1 e=.03,.28,.32,.38",100.,0.53,0.65),Part("pink bp=1450,1.2 trem=13,.56 e=.12,.35,.7,.58",110.,0.97,0.4)),
        Fire | Hearth => (4.,0.06,Part("wood k=.1",188.,0.05,0.44),Part("pink bp=970,.8 sweep=2 e=.05,.3,.1,.3",90.,0.54,0.5)),
        Forest if alternate => (6.,0.11,Part("wood k=.046",550.,0.04,0.19),Part("wood k=.09",380.,0.06,0.15)),
        Forest | Meadow | Jungle => (5.,0.26,Part("pink bp=3200,.6 trem=14,.45 e=.08,.24,.5,.24",100.,0.52,0.21),Part("noise hp=4000 e=.025,.12,.1,.2",100.,0.23,0.1)),
        Night if alternate => (6.,0.19,Part("pink bp=5700,7 trem=46,.94 e=.012,.045,.77,.04",110.,0.17,0.11),Part("pink bp=4300,9 trem=38,.95 e=.008,.03,.8,.04",110.,0.24,0.1)),
        Night | Frogs | Swamp => (7.,0.32,Part("tri vowel=u sl=-3 trem=21,.8 e=.03,.11,.6,.09",167.,0.32,0.105),Part("sine fm=2,1.4 sl=-4 e=.07,.1,.52,.12",124.,0.45,0.095)),
        Desert => (6.,0.33,Part("noise hp=3800 trem=23,.45 e=.18,.4,.2,.4",100.,0.87,0.1),Part("pink bp=1500,4 sweep=-2 e=.1,.4,.15,.25",100.,0.72,0.22)),
        Dawn | Farm => (8.,0.25,Part("sine breath=.12 sl=9 vib=23,.65 e=.01,.12,.2,.04",1280.,0.16,0.09),Part("tri sl=-6 breath=.14 e=.02,.18,.12,.07",2160.,0.24,0.08)),
        Beehive => (3.,0.46,Part("saw bp=850,2 sl=3 trem=48,.7 e=.23,.25,.9,.33",212.,0.81,0.09),Part("tri sl=-5 fm=3,2 vib=14,.8 e=.12,.24,.5,.5",203.,0.88,0.085)),
        Underwater => (4.,0.12,Part("brown lp=420 e=.03,.27,.2,.35",65.,0.52,0.47),Part("sine sl=13 fm=1.7,2,.06 e=.01,.18,0,.1",190.,0.24,0.13)),
        Boat => (5.,0.17,Part("wood k=.32",124.,0.1,0.27),Part("saw bp=950,7 sl=5 vib=13,.55 nz=.13 e=.12,.21,.3,.22",102.,0.57,0.08)),
        Cave if alternate => (10.,0.57,Part("brown bp=180,2.5 e=.43,.35,.65,.91",72.,2.05,0.75),Part("pink bp=1060,9 sweep=-1.3 e=.32,.43,.3,.63",94.,1.31,0.22)),
        Fountain | Dripping | Cave => (4.,0.068,Part("sine sl=14 e=.001,.04,0,.024",470.,0.055,0.34),Part("tube k=.32 send=1.8",305.,0.1,0.14)),
        City if alternate => (9.,0.45,Part("tri u=3,17 lp=520 sl=-5 e=.35,.4,.7,.6",116.,1.2,0.21),Part("noise bp=1400,.55 sweep=-2 e=.25,.45,.4,.75",90.,1.4,0.18)),
        Subway if alternate => (10.,0.58,Part("noise hp=3200 e=.02,.23,.32,.35",90.,0.52,0.2),Part("brown bp=310,1.2 sweep=-2 e=.02,.27,.21,.26",76.,0.33,0.71)),
        City | Subway | Construction => (9.,0.7,Part("brown lp=750 sweep=1.4 trem=13,.3 e=.44,.5,.9,.57",80.,1.8,0.81),Part("pink bp=1200,1.2 sweep=-2 e=.24,.4,.65,.8",90.,1.5,0.4)),
        Cafe if alternate => (11.,0.22,Part("brown bp=360,2 trem=32,.36 e=.05,.15,.76,.18",102.,1.37,0.51),Part("noise hp=3200 sweep=-1.4 e=.03,.26,.42,.24",100.,1.59,0.13)),
        Cafe | Restaurant => (7.,0.18,Part("glass k=.36",1370.,0.075,0.09),Part("noise bp=3200,.7 sweep=-1 e=.07,.25,.6,.09",100.,0.76,0.14)),
        Tavern | Market => (5.,0.135,Part("wood k=.18",142.,0.09,0.19),Part("metal k=.26",633.,0.08,0.068)),
        Library => (7.,0.17,Part("pink hp=2100 e=.03,.08,.4,.18",100.,0.2,0.19),Part("wood k=.08",187.,0.06,0.09)),
        Office | Lab => (6.,0.057,Part("snap k=.04",410.,0.025,0.1),Part("wood k=.04",370.,0.045,0.13)),
        Crowd => (8.,0.28,Part("pink vowel=o e=.2,.24,.6,.38",140.,0.9,0.38),Part("noise trem=12,.9 bp=1450,.8 e=.12,.5,.2,.42",100.,1.15,0.16)),
        TrainRide => (9.,0.15,Part("impact k=.2",63.,0.08,0.21),Part("metal k=.15 lp=1200",287.,0.09,0.08)),
        Airport | Airplane => (12.,0.72,Part("brown lp=220 sl=-4 e=.65,.65,.9,1",80.,2.4,0.6),Part("pink bp=800,2 sweep=-1.2 trem=19,.2 e=.5,.65,.65,.94",100.,2.1,0.25)),
        FactoryFloor | EngineRoom => (5.,0.21,Part("impact k=.35",58.,0.12,0.35),Part("noise hp=1800 sweep=-2 e=.012,.35,.2,.24",100.,0.52,0.24)),
        ServerRoom | Fan => return None,
        Reactor | Starship => (7.,0.4,Part("tri ring=1.07 sl=5 lp=550 e=.2,.41,.8,.35",87.,1.4,0.14),Part("noise bp=1400,4 sweep=-2.5 e=.15,.43,.45,.6",100.,1.23,0.25)),
        Space if alternate => (10.,0.73,Part("pink bp=3460,9 sweep=-3.2 trem=9,.45 e=.28,.45,.6,1",100.,1.45,0.16),Part("brown bp=118,3 sweep=1.2 e=.39,.4,.62,.85",90.,1.9,0.62)),
        Space | Drone | Ethereal => (12.,1.1,Part("pink bp=950,7 sweep=2.6 e=.8,.6,.55,1.3",90.,2.65,0.23),Part("brown bp=240,5 sweep=-1.4 e=.6,.4,.85,1.2",90.,2.5,0.5)),
        AlienPlanet | Cyberpunk => (6.,0.19,Part("pink ring=8 bp=2350,6 sweep=-2 e=.11,.12,.4,.26",100.,0.55,0.2),Part("sine fm=2.74,3 sl=7 trem=17,.7 e=.06,.2,.3,.32",326.,0.61,0.065)),
        Vacuum => (9.,0.12,Part("rim k=.04",280.,0.04,0.08),Part("noise bp=3200,2 e=.02,.3,.15,.3",100.,0.54,0.13)),
        Dungeon | Mine | Crypt => (8.,0.135,Part("impact k=.48",89.,0.1,0.25),Part("metal k=.58 send=1.9",375.,0.09,0.11)),
        Volcano | Battlefield | Siege => (9.,0.36,Part("brown lp=340 sweep=-2 e=.02,.56,.32,.87",80.,1.1,0.94),Part("pink bp=1200,.7 sweep=-1 e=.05,.37,.28,.48",100.,0.93,0.39)),
        Temple | Church | Meditation => (12.,0.38,Part("wood k=.22 send=1.8",117.,0.05,0.085),Part("pink bp=720,2 e=.32,.5,.25,.69",100.,1.2,0.085)),
        Haunted if alternate => (11.,0.16,Part("metal k=.15 lp=680",240.,0.06,0.12),Part("wood k=.28",91.,0.08,0.17)),
        Haunted | Tension => (8.,0.39,Part("wood k=.14",120.,0.087,0.22),Part("pink bp=600,9 sweep=1.8 trem=9,.6 e=.21,.29,.33,.55",100.,0.95,0.22)),
        BrownNoise | PinkNoise | WhiteNoise => return None,
    })
}

fn foreground(s: &mut Scene, kind: Kind) {
    if s.seconds < 0.5 || !s.seconds.is_finite() {
        return;
    }
    let Some((spacing, delay, first, second)) = details(kind, s.rng.bool()) else {
        return;
    };
    // Reuse two stereo paths even on ten-minute renders. Each track owns
    // a full-length mix bus, so a new track per incident would be expensive.
    let mut paths = [[Vec::new(), Vec::new()], [Vec::new(), Vec::new()]];
    let mut ends = [[0.; 2]; 2];
    let width = s.range(0.25, 0.88);
    let mut at = s.range(0.03, 0.62) * spacing.min(s.seconds);
    // Small impacts come in runs. A passing source or a long wash needs room.
    let clustered = first.2 < 0.35 && second.2 < 0.6;
    let mut repeats = 0;
    let mut lane = 0;
    let shapes = [first, second].map(|part| from_spec(part.0, &mut || s.rng.f64()));
    while at < s.seconds {
        let activity = s.activity_at(at);
        if repeats == 0 {
            lane = usize::from(s.rng.bool());
            if clustered && s.rng.f64() < activity * 0.55 {
                repeats = s.rng.usize(1..5);
            }
        }
        let distance = (s.range(0.46, 0.95) * activity.sqrt()).min(1.0);
        let speed = s.range(0.74, 1.32);
        for (index, Part(_, hz, gate, _)) in [first, second].into_iter().enumerate() {
            let start = at + index as f64 * delay * speed;
            if index == 1 && s.rng.f64() > 0.84 {
                continue;
            }
            let duration = (gate * speed).min(s.seconds - start - shapes[index].tail());
            if duration < 0.01 {
                continue;
            }
            let rest = start - ends[lane][index];
            if rest >= 0.001 {
                paths[lane][index].push(format!("r:{rest:.5}"));
            }
            paths[lane][index].push(format!("{:.1}hz:{duration:.5}@{distance:.3}", hz / speed));
            ends[lane][index] = start + duration;
        }
        let gap = if repeats > 0 {
            repeats -= 1;
            s.range(0.04, 0.31)
        } else {
            spacing * s.range(0.47, 1.91) / activity.clamp(0.6, 1.4)
        };
        at = (at + gap).max(ends[lane][0].max(ends[lane][1]) + 0.018);
    }
    for (path, side) in paths.into_iter().zip([-width, width]) {
        for (index, notes) in path.into_iter().enumerate() {
            if notes.is_empty() {
                continue;
            }
            s.tracks.push(Track {
                instrument: shapes[index].clone(),
                pan: if index == 0 { side } else { -side * 0.6 },
                gain: [first.3, second.3][index],
                notes: notes.join(" "),
                ..Track::default()
            });
        }
    }
}

pub fn generate(kind: Kind, mood: Mood, seed: &str, seconds: f64, looped: bool) -> Score {
    mix(&[kind], mood, seed, seconds, looped)
}

/// Several scenes heard at once; the first sets the room.
pub fn mix(kinds: &[Kind], mood: Mood, seed: &str, seconds: f64, looped: bool) -> Score {
    let kind = kinds.first().copied().unwrap_or_default();
    let rng_seed = seed_from(seed) ^ seed_from(kind.name());
    let mut rng = fastrand::Rng::with_seed(rng_seed);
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
        activity: Vec::new(),
        base: 0,
        tracks: Vec::new(),
    };
    let mut reverb = None;
    for current in std::iter::once(kind).chain(kinds.iter().skip(1).copied()) {
        scene.base = scene.tracks.len();
        scene.activity.clear();
        if current.group() != "noise" && scene.seconds.is_finite() && scene.seconds > 0. {
            let mut at = 0.0;
            let mut busy = scene.rng.bool();
            while at < scene.seconds {
                let level = if busy {
                    scene.range(1.0, 1.55)
                } else {
                    scene.range(0.22, 0.65)
                };
                scene.activity.push((at, level * (0.5 + character.density)));
                at += scene.range(2.5, 15.0).min(scene.seconds * 0.45);
                busy = !busy;
            }
        }
        let other = build(&mut scene, current, mood, key);
        reverb = reverb.or(other);
        foreground(&mut scene, current);
    }
    if let Some(r) = &mut reverb {
        r.mix = (r.mix + character.space * 0.4).min(0.6);
    }
    Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        noise_seed: Some(rng_seed as u32),
        peak: 0.8,
        loudness: Some(-23.0),
        loop_fade: fade,
        tracks: scene.tracks,
        reverb,
        ..Score::default()
    }
}
