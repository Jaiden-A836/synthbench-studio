//! Sound effects built from layers (transient, body, tail). The seed picks one of
//! several designs for each kind and then varies its pitch, timing and tone.

use crate::instruments::{drum, from_spec};
use crate::mood::{Character, Mood};
use crate::score::{
    Drum, Echo, Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Wave,
};
use crate::{seed_from, spec};

library! {
    /// A sound effect. Those without a recipe are designed in code below.
    Kind {
        Confirm "confirm" "ui" "ok yes accept"
            "",
        Error "error" "ui" "fail wrong denied"
            "",
        Click "click" "ui" "button tap"
            "",
        Hover "hover" "ui" ""
            "",
        Notify "notify" "ui" "notification"
            "",
        Alarm "alarm" "alert" "siren warning"
            "",
        Coin "coin" "game" "pickup money"
            "",
        Powerup "powerup" "game" "power-up boost"
            "",
        Levelup "levelup" "game" "level-up"
            "",
        Heal "heal" "magic" "health restore"
            "",
        Magic "magic" "magic" "spell"
            "",
        Teleport "teleport" "magic" "portal warp"
            "",
        Jump "jump" "movement" "hop"
            "",
        Land "land" "movement" "landing"
            "",
        Step "step" "movement" "footstep"
            "",
        Door "door" "foley" ""
            "",
        Laser "laser" "scifi" ""
            "",
        Blaster "blaster" "weapon" "shot pew"
            "",
        Sword "sword" "weapon" "slash blade"
            "",
        Hit "hit" "combat" "impact"
            "",
        Explosion "explosion" "combat" "boom blast"
            "",
        Whoosh "whoosh" "movement" "swoosh swish"
            "",
        Drop "drop" "foley" ""
            "",
        Bubble "bubble" "nature" ""
            "",
        Engine "engine" "vehicle" "motor rev"
            "",
        Thunder "thunder" "nature" ""
            "",
        Select "select" "ui" "choose"
            "root=700~1100; sine d=.05; tri n=7 at=.035 d=.07 g=.7 | root=900~1400; square lp=3000 d=.03; square lp=3000 n=5 at=.03 d=.05 | root=600~900; kalimba k=.25",
        Back "back" "ui" "return undo"
            "root=600~900; sine d=.05; sine n=-7 at=.045 d=.08 | root=500~800; tri sl=-7 d=.09",
        Cancel "cancel" "ui" "abort close"
            "root=420~620; square lp=1800 d=.07; square lp=1800 n=-5 at=.07 d=.1",
        Toggle "toggle" "ui" "switch flip"
            "root=1200~1900; tri d=.02; tri n=12 at=.04 d=.025 g=.7 | noise hp=3000 d=.008; wood f=900~1300 k=.05 at=.03",
        OpenMenu "open-menu" "ui" "menu popup"
            "root=350~500; sine n=0,7,12 gap=.035 d=.035 | noise bp=900,1.5 sweep=3 e=.06,.08,0,.03 d=.14 g=.6; sine f=600~800 sl=7 d=.12",
        CloseMenu "close-menu" "ui" "dismiss"
            "root=350~500; sine n=12,7,0 gap=.035 d=.035 | noise bp=2400,1.5 sweep=-3 e=.02,.1,0,.03 d=.12 g=.6; sine f=600~800 sl=-7 d=.12",
        Slider "slider" "ui" "scrub"
            "root=1500~2200; tri d=.012 x=6 every=.028 rise=1",
        Type "type" "ui" "keyboard typing key"
            "noise hp=2500 d=.012 x=5~9 every=.06~.11 j=3; wood f=500~800 k=.04 x=5~9 every=.06~.11 g=.6",
        Message "message" "ui" "chat text-message"
            "root=800~1100; vibraphone k=.5; vibraphone n=5 at=.1 k=.7 | root=650~900; marimba k=.3; marimba n=4 at=.09 k=.3; marimba n=9 at=.18 k=.5",
        Achievement "achievement" "game" "trophy unlock"
            "root=520~660; glass n=0,4,7 gap=.09 k=.5; glass n=12 at=.27 k=1.4; square lp=3500 n=12,16,19 gap=.05 at=.27 d=.05 g=.3; room=.6,.25",
        Collect "collect" "game" "gather loot"
            "root=700~1000; square duty=.25 n=0,7,12 gap=.045 d=.045 | root=900~1200; glass k=.4; glass n=7 at=.06 k=.6",
        Gem "gem" "game" "diamond jewel crystal"
            "root=1400~2000; glass k=.6 x=3 every=.05 rise=4; sine n=24 at=.05 d=.25 g=.2; room=.5,.25",
        KeyPickup "key-pickup" "game" "keys"
            "root=2200~3000; metal k=.18 x=4 every=.045~.08 j=4; metal n=5 at=.05 k=.3 g=.5",
        Chest "chest" "game" "treasure"
            "wood f=160~220 k=.18; noise bp=600,2 lfo=14,1 e=.1,.2,.4,.1 d=.35 g=.5; glass f=900~1100 n=0,4,7,12 gap=.07 at=.35 k=.9; room=.55,.22",
        VictorySting "victory-sting" "musical" "win success-fanfare"
            "root=260~340; saw u=4,14 lp=2600 n=0,4,7 gap=.13 d=.13; saw u=5,14 lp=3000 n=12 at=.39 e=.01,.3,.7,.4 d=.6; saw u=4,12 lp=2000 n=7 at=.39 e=.01,.3,.7,.4 d=.6; timpani f=65 k=1.2 at=.39; room=.7,.3",
        DefeatSting "defeat-sting" "musical" "gameover lose"
            "root=220~300; saw u=3,14 lp=1600 n=0,-1,-2 gap=.28 d=.28 vib=5,.2; saw u=4,20 lp=1100 n=-7 at=.84 e=.03,.4,.6,.5 d=.9 vib=5,.4; timpani f=49 k=1.6 at=.84; room=.75,.3",
        Combo "combo" "game" "streak multiplier"
            "root=500~700; square duty=.3 lp=4000 d=.05 x=4~7 every=.06 rise=2; sine n=24 d=.04 x=4~7 every=.06 rise=2 g=.4",
        Countdown "countdown" "game" "timer ready"
            "root=600~800; sine d=.09 x=3 every=.5; sine n=12 at=1.5 d=.35",
        Tick "tick" "game" "clock"
            "wood f=1400~2000 k=.04 x=4 every=.5; wood f=1000~1300 k=.05 at=.25 x=4 every=.5",
        Spawn "spawn" "game" "appear"
            "sine f=120~200 sl=24 e=.2,.2,.3,.2 d=.45; noise bp=700,3 sweep=4 e=.3,.15,.2,.15 d=.45 g=.6; glass f=800~1000 n=0,7,14 gap=.03 at=.4 k=.6; room=.6,.3",
        Despawn "despawn" "game" "vanish disappear"
            "sine f=600~900 sl=-30 e=.01,.4,0,.1 d=.45; noise bp=3000,3 sweep=-4 e=.01,.35,0,.1 d=.4 g=.6; room=.6,.3",
        Respawn "respawn" "game" "revive rebirth"
            "root=300~420; sine n=0,7,12,19,24 gap=.07 e=.02,.2,.3,.3 d=.2; saw u=5,20 lp=600,1,3,.6 e=.4,.3,.3,.4 d=.6 g=.4; room=.8,.35",
        Checkpoint "checkpoint" "game" "save saved"
            "root=520~640; vibraphone k=.8; vibraphone n=7 at=.12 k=.8; vibraphone n=12 at=.24 k=1.4; room=.5,.22",
        Shield "shield" "game" "barrier block-up"
            "saw ring=2.76 lp=2500 f=180~260 e=.12,.3,.4,.3 d=.55 trem=22,.4; sine f=500~700 sl=12 e=.1,.3,0,.1 d=.4 g=.5; room=.5,.2",
        Quest "quest" "game" "mission objective"
            "root=330~440; saw u=3,8 lp=1800,.8,1.5,.2 n=0,0,7 gap=.14 e=.03,.15,.7,.1 d=.13; saw u=4,10 lp=2000,.8,1.5,.3 n=12 at=.42 e=.05,.3,.8,.5 d=.8; timpani f=65 k=1 at=.42; room=.65,.28",
        Dash "dash" "movement" "dodge roll"
            "noise bp=800~1400,1.5 sweep=3 e=.02,.14,0,.04 d=.2; sine f=200~300 sl=14 d=.14 g=.35",
        Slide "slide" "movement" "skid"
            "noise bp=1200~2000,1 sweep=-2 e=.03,.4,.2,.12 d=.45 trem=40,.3; brown lp=600 e=.02,.4,0,.1 d=.45 g=.7",
        Climb "climb" "movement" "ladder rope"
            "noise bp=700~1200,2 d=.05 x=4 every=.17~.24 j=3; wood f=180~260 k=.08 x=4 every=.17~.24 g=.7",
        Swim "swim" "movement" "swimming stroke"
            "noise lp=900 lfo=9,1.6 e=.08,.3,.2,.2 d=.45; sine f=250~600 sl=12 d=.04 x=6~10 every=.05 j=9 g=.35",
        Splash "splash" "movement" "dive water-impact"
            "noise lp=5000 sweep=-4 e=.004,.5,0,.2 d=.6; brown lp=500 e=.004,.3,0,.1 d=.35; sine f=300~900 sl=14 d=.035 x=10~16 at=.12 every=.02~.06 j=12 g=.3; room=.3,.12",
        Wings "wings" "movement" "flap fly bird-wings"
            "noise bp=600~900,1.2 e=.05,.08,0,.04 d=.13 x=4~6 every=.16~.2",
        Skate "skate" "movement" "skateboard"
            "noise bp=1800,1 e=.05,.6,.4,.2 d=.8 trem=55,.35; wood f=300 k=.06 x=2 every=.6~.7",
        Parachute "parachute" "movement" "glide"
            "noise bp=500,.8 e=.01,.3,.3,.4 d=.9 lfo=13,.9; noise lp=2500 d=.08",
        Creak "creak" "foley" "squeak wood-creak"
            "saw f=90~160 bp=900~1500,7 lfo=7,1.4 e=.06,.3,.5,.1 d=.55 vib=9,1.5 nz=.1",
        Zipper "zipper" "foley" "zip"
            "noise bp=3000,3 sweep=2 e=.01,.2,.8,.03 d=.35 trem=70,1",
        Paper "paper" "foley" "page rustle book"
            "noise hp=2500~4000 e=.02,.09,0,.03 d=.13 x=3~5 every=.07~.12 j=2 trem=45,.7",
        Cloth "cloth" "foley" "fabric equip"
            "noise lp=2600 e=.04,.12,0,.05 d=.18 x=2~3 every=.1~.15",
        GlassBreak "glass-break" "foley" "shatter smash-glass"
            "noise hp=3500 d=.09; glass f=1800~4200 k=.5 x=14~22 every=.008~.035 j=14 g=.5; noise hp=5000 d=.02 x=8 at=.08 every=.03~.08 g=.5; room=.4,.15",
        WoodBreak "wood-break" "foley" "crack splinter crate"
            "noise bp=900,1 d=.07; wood f=180~420 k=.14 x=6~9 every=.012~.04 j=7; noise bp=2200,2 d=.015 x=7 every=.02~.06 g=.6; room=.3,.12",
        RockBreak "rock-break" "foley" "stone crumble rubble"
            "brown lp=800 e=.004,.5,0,.2 d=.6; noise lp=2000~3000 d=.05 x=14~20 every=.015~.06 j=10 g=.6; wood f=80~140 k=.12 x=4 every=.05~.12",
        MetalClang "metal-clang" "foley" "clank anvil pipe"
            "metal f=300~600 k=1.2; bar f=700~900 k=.6 g=.5; noise hp=3000 d=.02; room=.45,.2",
        Chain "chain" "foley" "shackles rattle"
            "metal f=900~1800 k=.12 x=12~18 every=.025~.07 j=8; noise hp=4000 d=.01 x=10 every=.04~.08 g=.4",
        Lock "lock" "foley" "unlock latch"
            "wood f=1400~1900 k=.04; metal f=700~900 k=.08 at=.11; noise hp=2500 d=.012 at=.11 g=.7",
        Drawer "drawer" "foley" "slide-open cabinet"
            "noise lp=1100 e=.04,.2,.6,.05 d=.32 trem=28,.5; wood f=130~180 k=.14 at=.33",
        Window "window" "foley" "shutter"
            "noise bp=1300,2 e=.05,.2,.4,.06 d=.3; wood f=220~300 k=.12 at=.3; glass f=1500~1900 k=.1 at=.31 g=.3",
        Camera "camera" "foley" "shutter-click photo snapshot"
            "noise hp=2000 d=.015; metal f=1800~2400 k=.04 g=.5; noise bp=1500,2 d=.03 at=.07; wood f=700~900 k=.03 at=.075",
        Pour "pour" "foley" "liquid drink fill"
            "noise bp=900~1400,3 sweep=2 lfo=14,.8 e=.08,.2,.8,.15 d=1.1; sine f=500~1400 sl=9 d=.03 x=18~26 every=.03~.05 j=9 g=.25",
        Eat "eat" "foley" "crunch bite chew"
            "noise bp=1600~2600,1.2 e=.005,.08,0,.02 d=.1 x=3~4 every=.2~.28 j=3; wood f=250~400 k=.03 x=3~4 every=.2~.28 g=.4",
        Heartbeat "heartbeat" "foley" "pulse heart"
            "sine f=48~60 sl=-6 dr=2 e=.01,.14,0,.05 d=.16 x=3 every=.85; sine f=42~52 sl=-6 dr=2 at=.24 e=.01,.12,0,.05 d=.14 x=3 every=.85 g=.7",
        Breath "breath" "creature" "gasp sigh"
            "pink bp=900~1500,.8 e=.35,.3,.3,.3 d=.8; pink bp=700,1 at=1 e=.2,.6,0,.2 d=.9 g=.7",
        Typewriter "typewriter" "foley" "retro-typing"
            "metal f=1200~1500 k=.05 x=6~9 every=.11; noise hp=2000 d=.015 x=6~9 every=.11; bell f=2100 k=.6 at=1.1 g=.4",
        Dice "dice" "foley" "roll-dice board-game"
            "wood f=700~1300 k=.045 x=9~14 every=.035~.08 j=8; noise bp=2500,2 d=.012 x=8 every=.05~.09 g=.4",
        Card "card" "foley" "shuffle deal"
            "noise bp=3500~5000,1.5 e=.004,.05,0,.01 d=.06 x=1~3 every=.09",
        CoinsSpill "coins-spill" "game" "money-bag jackpot"
            "glass f=2200~3600 k=.2 x=20~30 every=.02~.06 j=7 g=.6; metal f=1500~2400 k=.15 x=10 every=.05~.09 j=6 g=.4; room=.35,.15",
        Bow "bow" "weapon" "arrow archer"
            "pluck f=90~130 k=.25 bright=.6; noise bp=2500,2 sweep=-2 e=.02,.2,0,.05 d=.25 at=.03 g=.7",
        ArrowHit "arrow-hit" "weapon" "thunk impale"
            "wood f=200~300 k=.12; noise lp=1500 d=.03; pluck f=180~260 k=.18 g=.4",
        Crossbow "crossbow" "weapon" "bolt"
            "metal f=500~700 k=.06; pluck f=70~90 k=.2 bright=.8; noise bp=1800,1.5 sweep=-3 e=.01,.15,0,.03 d=.18 at=.02",
        Pistol "pistol" "weapon" "handgun"
            "",
        Rifle "rifle" "weapon" "assault-rifle"
            "",
        Shotgun "shotgun" "weapon" "pump-action"
            "",
        Sniper "sniper" "weapon" "sharpshooter"
            "",
        Machinegun "machinegun" "weapon" "automatic minigun burst"
            "",
        Cannon "cannon" "weapon" "artillery mortar"
            "",
        Reload "reload" "weapon" "magazine cock"
            "metal f=500~700 k=.05; noise hp=2000 d=.02; noise bp=1500,2 e=.02,.1,0,.02 d=.12 at=.18; metal f=800~1000 k=.06 at=.42; wood f=300 k=.04 at=.43",
        EmptyClick "empty-click" "weapon" "dry-fire"
            "metal f=1500~2000 k=.025; noise hp=3000 d=.008",
        Knife "knife" "weapon" "dagger stab"
            "noise bp=4000~6000,3 sweep=1.5 e=.02,.08,0,.03 d=.12; noise lp=900 d=.06 at=.1; sine f=120 sl=-8 d=.07 at=.1",
        Axe "axe" "weapon" "chop cleave"
            "noise bp=1200,1 sweep=2 e=.08,.08,0,.02 d=.17; wood f=110~160 k=.2 at=.16; noise lp=2500 d=.05 at=.16; kick f=65 k=.18 at=.16",
        Hammer "hammer" "weapon" "mace smash warhammer"
            "noise bp=500,1 sweep=2 e=.12,.08,0,.02 d=.2; impact f=45~55 k=.7 at=.2; metal f=250~350 k=.5 at=.2 g=.5; room=.45,.18",
        SwordClash "sword-clash" "combat" "parry blades-clash"
            "metal f=900~1400 k=.7; bar f=1800~2600 k=.5 g=.6; noise hp=4000 d=.04; saw f=2500~3500 ring=1.41 hp=2000 e=.001,.15,0,.05 d=.18 g=.25; room=.5,.2",
        Unsheathe "unsheathe" "weapon" "draw-sword"
            "noise bp=2500,4 sweep=2.5 e=.05,.3,.2,.1 d=.4; bar f=1500~2200 k=1 at=.28 g=.5; room=.4,.18",
        Whip "whip" "weapon" "lash crack-whip"
            "noise bp=600,1.5 sweep=4 e=.18,.04,0,.01 d=.21; noise hp=2000 d=.035 at=.21 dr=5; room=.4,.15",
        Grenade "grenade" "combat" "pin frag"
            "metal f=2000 k=.05; noise lp=4000 sweep=-5 at=.7 e=.001,.7,0,.3 d=.8 dr=3; boom f=40~50 k=.8 at=.7; noise hp=3000 d=.015 at=.95 x=8 every=.04~.1 g=.4; room=.7,.25",
        Rocket "rocket" "combat" "missile launch"
            "noise lp=1200 sweep=2.5 e=.05,.8,.4,.4 d=1.1 dr=3; brown lp=600 e=.02,.6,.4,.4 d=1.1; sine f=200~260 sl=14 d=.9 g=.3; room=.5,.2",
        Flamethrower "flamethrower" "combat" "fire-blast burn"
            "pink lp=2200 lfo=17,.6 e=.1,.2,.85,.3 d=1.4 dr=2.5; brown lp=500 e=.05,.2,.9,.3 d=1.4; noise hp=4000 d=.008 x=25 every=.04~.07 g=.35",
        Punch "punch" "combat" "jab fist"
            "noise lp=1800~2600 d=.05 dr=2; kick f=70~100 k=.13; noise bp=700,1 sweep=2 e=.05,.04,0,.01 d=.08 g=.4",
        KickHit "kick-hit" "combat" "stomp"
            "noise lp=1200 d=.08 dr=2.5; boom f=55~70 k=.22; wood f=180 k=.05 g=.5",
        Slap "slap" "combat" "smack"
            "noise bp=1800~2600,.9 d=.06 dr=3; noise hp=3000 d=.025; wood f=500 k=.03 g=.5; room=.2,.1",
        Block "block" "combat" "guard deflect"
            "wood f=150~220 k=.12; metal f=350~500 k=.22 g=.6; noise lp=2500 d=.035",
        Critical "critical" "combat" "crit headshot"
            "impact f=60~75 k=.5; metal f=1100~1500 k=.8 g=.45; noise hp=3000 d=.05 dr=3; saw f=900~1100 sl=-20 lp=3500 e=.001,.25,0,.05 d=.3 g=.4; room=.5,.22",
        Damage "damage" "combat" "hurt ouch player-hit"
            "square lp=1500 f=140~200 sl=-10 dr=3 e=.002,.2,0,.05 d=.23; noise lp=900 d=.09; noise crush=6 d=.06 g=.5",
        Death "death" "combat" "die killed ko"
            "saw f=260~340 sl=-30 lp=1800 vib=8,.8 e=.01,.9,.2,.2 d=1; brown lp=400 at=.55 e=.004,.3,0,.1 d=.35; boom f=50 k=.5 at=.6; room=.6,.25",
        WarHorn "war-horn" "combat" "battle-horn call-to-arms"
            "saw u=5,14 oct=-12,.6 f=110~147 lp=900,1.2,1.2,.8 vib=4.5,.12,.6 e=.25,.4,.85,.5 d=1.8; saw u=3,10 f=165~220 lp=1200 at=.15 e=.3,.4,.8,.5 d=1.65 g=.5; room=.9,.38",
        WarDrums "war-drums" "combat" "battle-drums march-drums"
            "taiko f=52~62 k=1 x=4 every=.5; taiko f=95~110 k=.35 x=8 every=.25 at=.125 g=.55; taiko f=52 k=1.4 at=2; room=.7,.28",
        Shockwave "shockwave" "combat" "nova pulse-blast"
            "sine f=160~220 sl=-36 dr=2 e=.002,1,0,.2 d=1.1; noise bp=1500,1 sweep=-5 e=.002,.8,0,.2 d=.9; boom f=38 k=1; room=.7,.3",
        BigExplosion "big-explosion" "combat" "nuke detonation"
            "noise lp=6000 sweep=-6 e=.001,2.4,0,.6 d=2.6 dr=3; brown lp=300 e=.01,2.6,0,.8 d=2.8 dr=2; boom f=28~36 k=2.2; noise lp=1200 d=.12 x=18 at=.3 every=.06~.16 j=8 g=.4; room=.95,.35",
        Debris "debris" "combat" "shrapnel"
            "wood f=100~600 k=.09 x=20~30 every=.02~.07 j=16; noise bp=2000,2 d=.02 x=20 every=.03~.07 j=10 g=.5; room=.4,.15",
        Fireball "fireball" "magic" "flame-spell fire-magic"
            "pink lp=900 sweep=3 lfo=13,.8 e=.25,.3,.6,.3 d=.7 dr=2; sine f=90~130 sl=10 d=.6 g=.5; noise lp=3000 sweep=-4 at=.7 e=.002,.6,0,.2 d=.7; boom f=45 k=.7 at=.7; room=.6,.22",
        Ice "ice" "magic" "frost freeze cryo"
            "glass f=1600~3200 k=.6 x=10~16 every=.025~.06 j=12 g=.5; noise hp=5000 e=.2,.4,.2,.2 d=.7 g=.4; sine f=2000~2600 sl=-12 vib=14,.6 e=.05,.5,0,.2 d=.6 g=.35; room=.75,.35",
        Lightning "lightning" "magic" "electric-spell zap shock"
            "noise hp=2000 d=.015 x=14~20 every=.012~.04 dr=6; saw f=90~140 fm=7.3,5 hp=600 trem=60,.9 e=.005,.5,.2,.1 d=.55; boom f=45 k=.6 at=.05; room=.6,.22",
        WindSpell "wind-spell" "magic" "gust air-magic"
            "noise bp=600~900,4 sweep=2.5 lfo=3,1.2 e=.3,.4,.5,.4 d=1.1; pink bp=1500,2 e=.4,.3,.3,.3 d=1 g=.5; room=.7,.3",
        EarthSpell "earth-spell" "magic" "quake ground stone-magic"
            "brown lp=250 lfo=11,1 e=.2,.6,.5,.5 d=1.3 dr=3; wood f=60~110 k=.25 x=8~12 every=.07~.13 j=6; boom f=34 k=1.2 at=.5; room=.6,.22",
        WaterSpell "water-spell" "magic" "aqua wave-magic"
            "noise bp=700,3 sweep=2 lfo=9,1.5 e=.2,.3,.5,.3 d=.9; sine f=300~1200 sl=14 d=.05 x=16~24 every=.025~.05 j=10 g=.3; room=.6,.3",
        Holy "holy" "magic" "divine light blessing angel"
            "root=330~440; saw u=6,12 vowel=a e=.4,.3,.9,.9 d=1.5 vib=5,.15; saw u=6,12 vowel=a n=4 e=.5,.3,.9,.9 d=1.4 g=.8; saw u=6,12 vowel=o n=7 e=.6,.3,.9,.9 d=1.3 g=.7; glass n=24 at=.3 k=1.8 g=.3; room=.95,.5",
        Curse "curse" "magic" "hex necromancy dark-magic"
            "saw u=5,35 f=70~100 lp=700,2 lfo=4,1.5 e=.3,.4,.6,.6 d=1.3 dr=3; square ring=1.41 f=200~300 sl=-12 lp=1600 e=.2,.6,.2,.3 d=1.1 g=.4; room=.85,.4",
        Charge "charge" "magic" "charging energy-build"
            "saw u=4,18 f=80~120 sl=36 lp=300,3 sweep=5 trem=14,.5 e=.9,.1,.9,.08 d=1.3; sine f=300 sl=36 e=1,.1,.8,.06 d=1.3 g=.4; room=.5,.2",
        ReleaseBlast "release-blast" "magic" "energy-blast beam-fire"
            "saw u=7,28 f=200~300 sl=-14 lp=4000 sweep=-3 e=.005,.7,.3,.2 d=.9 dr=2; noise lp=5000 sweep=-4 e=.002,.6,0,.2 d=.7; boom f=44 k=.7; room=.65,.28",
        Buff "buff" "magic" "enchant power-boost"
            "root=300~400; tri u=3,10 n=0,4,7,12,16 gap=.06 e=.01,.15,.3,.2 d=.12; glass n=24 at=.3 k=.9 g=.5; room=.6,.3",
        Debuff "debuff" "magic" "weaken slow-spell poison"
            "root=500~650; square lp=1400 n=12,8,6,0,-4 gap=.08 vib=11,.8 d=.09; noise bp=600,3 sweep=-3 e=.05,.4,0,.1 d=.45 g=.4; room=.5,.25",
        Sparkle "sparkle" "magic" "shimmer twinkle fairy"
            "glass f=2000~3000 n=0,4,7,11,14 gap=.04 k=.5; glass f=2500~5000 k=.35 x=10~16 every=.04~.09 j=12 g=.35; room=.8,.4",
        Summon "summon" "magic" "conjure ritual"
            "saw u=5,14 vowel=o f=65~90 e=.6,.3,.9,.6 d=1.8; sine f=80~110 sl=24 e=1.4,.2,.5,.2 d=1.7 g=.5; gong f=90 k=2.5 at=1.6; noise bp=800,3 sweep=4 e=1.3,.2,.3,.2 d=1.6 g=.5; room=.9,.42",
        Ufo "ufo" "scifi" "alien-ship saucer"
            "sine f=400~700 vib=7,4 e=.3,.2,.9,.4 d=1.6; sine f=200~350 ring=1.5 vib=5,2 e=.4,.2,.8,.4 d=1.6 g=.5; room=.6,.3",
        Beep "beep" "scifi" "blip computer"
            "sine f=800~2400 d=.07 x=1~3 every=.11 j=5",
        Computer "computer" "scifi" "data terminal processing"
            "square duty=.3 lp=4000 f=500~2500 d=.035 x=16~24 every=.045 j=14",
        Scan "scan" "scifi" "radar sonar-sweep"
            "sine f=600~900 sl=19 trem=28,.8 e=.05,.2,.8,.1 d=1; glass f=1800 k=.3 at=1; room=.6,.3",
        Sonar "sonar" "scifi" "ping submarine"
            "sine f=900~1300 e=.004,.7,0,.2 d=.75; room=.9,.3; echo=.6,.45,.35",
        Forcefield "forcefield" "scifi" "energy-field hum-shield"
            "saw u=3,8 f=60~90 ring=4 lp=1400 lfo=6,1 e=.3,.2,.9,.4 d=1.6; sine f=240~320 trem=17,.6 e=.3,.2,.8,.4 d=1.6 g=.4; room=.4,.18",
        Hologram "hologram" "scifi" "projection"
            "sine fm=4.7,2 f=600~900 trem=34,.8 e=.1,.3,.5,.2 d=.8; noise bp=3000,6 lfo=12,1 e=.1,.3,.3,.2 d=.8 g=.3; room=.5,.25",
        Warp "warp" "scifi" "hyperdrive lightspeed"
            "saw u=7,30 f=50~80 sl=42 lp=300 sweep=6 e=1.1,.2,.9,.1 d=1.4 dr=2; noise bp=500,2 sweep=4 e=1,.3,.8,.1 d=1.4; boom f=36 k=1 at=1.4; room=.8,.3",
        Railgun "railgun" "scifi" "coil-gun"
            "sine f=200 sl=30 e=.35,.05,.8,.02 d=.4; noise hp=1500 d=.05 at=.4 dr=6; saw f=1400~1800 sl=-36 e=.001,.5,0,.1 d=.55 at=.4; boom f=42 k=.8 at=.4; room=.6,.25",
        Plasma "plasma" "scifi" "plasma-rifle ion"
            "saw fm=2.3,3,.15 f=500~800 sl=-22 lp=3500 e=.002,.2,0,.05 d=.23 dr=2; noise bp=2500,2 sweep=-3 d=.12 g=.5; room=.3,.12",
        Photon "photon" "scifi" "phaser ray-gun"
            "square f=1200~1800 sl=-18 vib=40,2 lp=4500 e=.002,.3,0,.06 d=.33; room=.3,.15",
        Robot "robot" "scifi" "droid bot-talk"
            "square vowel=a f=150~400 d=.08~.16 x=4~7 every=.15 j=9 ring=.5; square vowel=i f=300~600 d=.06 at=.05 x=4 every=.2 j=9 g=.6",
        Servo "servo" "scifi" "mech actuator hydraulics"
            "saw f=200~320 sl=7 bp=1500,3 trem=70,.5 e=.05,.1,.8,.05 d=.4; noise hp=3000 e=.02,.2,0,.05 d=.25 at=.42 g=.4",
        PowerDown "power-down" "scifi" "shutdown offline"
            "saw u=3,12 f=300~420 sl=-34 lp=2500 sweep=-4 e=.01,1.3,.2,.1 d=1.4; sine f=150 sl=-24 d=1.3 g=.5",
        PowerOn "power-on" "scifi" "boot startup online"
            "saw u=3,12 f=50~70 sl=28 lp=400 sweep=4 e=.8,.2,.6,.2 d=1; sine f=900~1100 at=1 d=.09; sine f=1350~1600 at=1.12 d=.16; room=.4,.18",
        Airlock "airlock" "scifi" "hatch pressure"
            "noise hp=1800 e=.02,.7,.2,.2 d=.9; boom f=50 k=.4 at=.9; metal f=200 k=.6 at=.9 g=.5; room=.55,.2",
        Glitch "glitch" "scifi" "corrupt digital-error"
            "square crush=4 f=80~3000 d=.015~.05 x=12~20 every=.025~.06 j=30; noise crush=3 d=.02 x=8 every=.05~.1 g=.6",
        Radio "radio" "scifi" "static walkie transmission"
            "noise bp=1800,2 lfo=8,1.5 e=.01,.1,.8,.05 d=.9 crush=6; sine f=600~2000 sl=19 e=.1,.3,.4,.1 d=.5 at=.2 g=.3; square f=1000 d=.06 at=.95 g=.5",
        Alien "alien" "creature" "extraterrestrial"
            "saw vowel=e f=200~500 fm=1.5,3 vib=12,3 e=.05,.3,.6,.15 d=.3~.6 x=2~4 every=.5 j=7; room=.5,.25",
        Zombie "zombie" "creature" "undead moan"
            "saw vowel=o f=70~110 nz=.2 vib=3,.7 dr=3 sl=-3 e=.3,.4,.7,.4 d=1.3; saw vowel=a f=75~120 nz=.3 at=.2 e=.3,.5,.3,.3 d=1 g=.5; room=.5,.2",
        Monster "monster" "creature" "beast growl-monster"
            "saw u=3,30 vowel=a f=55~85 nz=.3 trem=26,.6 dr=6 sl=-4 e=.08,.4,.7,.35 d=1.1; brown lp=400 trem=30,.7 e=.05,.4,.6,.3 d=1.1; room=.5,.2",
        Dragon "dragon" "creature" "wyrm roar-dragon"
            "saw u=5,45 vowel=a f=65~95 nz=.4 vib=6,1.2 dr=8 sl=-7 e=.2,.8,.6,.6 d=2; pink lp=1500 lfo=15,.7 e=.3,.6,.5,.6 d=1.9 dr=3 g=.8; boom f=38 k=1.5; room=.85,.32",
        Roar "roar" "creature" "lion tiger bear"
            "saw u=4,35 vowel=o f=90~130 nz=.35 trem=32,.5 dr=7 sl=-6 e=.1,.6,.5,.4 d=1.3; brown lp=600 e=.1,.6,.4,.4 d=1.2; room=.5,.2",
        Growl "growl" "creature" "snarl"
            "saw u=2,20 vowel=o f=60~90 trem=36,.85 dr=4 nz=.15 e=.15,.3,.7,.3 d=.9",
        Dog "dog" "creature" "bark woof puppy"
            "saw vowel=o f=280~420 sl=-7 nz=.15 dr=3 e=.008,.14,0,.04 d=.16 x=2~3 every=.3 j=2; room=.3,.12",
        Cat "cat" "creature" "meow kitten"
            "saw vowel=a f=500~700 sl=-4 vib=5,.6 e=.08,.3,.6,.18 d=.6; saw vowel=i f=600~750 e=.02,.12,0,.02 d=.14 g=.5",
        Bird "bird" "creature" "chirp tweet"
            "sine f=2200~3800 sl=9 d=.05~.09 x=3~6 every=.13 j=8; room=.3,.14",
        Crow "crow" "creature" "raven caw"
            "saw vowel=a f=500~650 nz=.3 dr=5 sl=-3 e=.02,.2,.4,.08 d=.3 x=2~3 every=.42; room=.4,.16",
        Owl "owl" "creature" "hoot"
            "sine vowel=u breath=.15 f=330~420 sl=-1 vib=5,.2 e=.06,.2,.7,.15 d=.35; sine f=330~420 breath=.15 sl=-2 e=.08,.3,.6,.25 d=.7 at=.55; room=.7,.3",
        Wolf "wolf" "creature" "howl"
            "saw vowel=u f=320~420 sl=5 vib=4.5,.5,.4 e=.35,.5,.8,.7 d=2; sine f=320~420 sl=5 breath=.1 e=.35,.5,.7,.7 d=2 g=.5; room=.9,.4",
        Horse "horse" "creature" "neigh gallop-horse"
            "saw vowel=e f=500~650 sl=-14 vib=13,1.8 nz=.2 e=.05,.6,.3,.2 d=.9; wood f=200~260 k=.07 x=6 at=1 every=.15",
        Frog "frog" "creature" "ribbit croak"
            "square vowel=o f=90~130 trem=40,1 e=.01,.15,.5,.05 d=.18 x=2 every=.28; square vowel=a f=150 trem=45,1 at=.14 d=.1",
        Insect "insect" "creature" "bug buzz bee fly-insect"
            "saw f=180~260 vib=11,.9 trem=47,.6 bp=2200,1.5 e=.2,.3,.8,.3 d=1.2",
        Snake "snake" "creature" "hiss"
            "noise hp=4500 e=.15,.6,.5,.4 d=1.2; noise bp=7000,3 lfo=8,.5 e=.2,.5,.4,.3 d=1.1 g=.6",
        Slime "slime" "creature" "squish goo blob"
            "noise lp=900,4 sweep=2 lfo=13,2 e=.02,.2,.2,.08 d=.3; sine f=120~220 sl=14 fm=.5,3 d=.2 g=.6; sine f=300~900 sl=12 d=.03 x=6 every=.04 j=12 g=.3",
        Squeak "squeak" "cartoon" "mouse rubber-duck"
            "sine f=1500~2600 sl=7 vib=20,.8 e=.01,.1,.5,.04 d=.14 x=1~3 every=.18 j=3",
        Boing "boing" "cartoon" "spring bounce-spring"
            "sine f=140~220 sl=7 vib=16,5 e=.004,.7,0,.1 d=.75; tri f=280~440 vib=16,5 e=.004,.4,0,.1 d=.45 g=.4",
        Pop "pop" "cartoon" "cork bubble-pop"
            "sine f=300~600 sl=24 e=.002,.05,0,.01 d=.06; noise hp=1500 d=.008 g=.4",
        Bonk "bonk" "cartoon" "bang-head clonk"
            "wood f=250~400 k=.18; sine f=180~260 sl=-12 d=.12; bar f=900 k=.15 g=.3",
        SlideWhistle "slide-whistle" "cartoon" "whistle-slide falling"
            "sine breath=.15 f=400~600 sl=24 vib=6,.3 e=.03,.05,.9,.06 d=.6; sine breath=.15 f=1500~1900 sl=-28 at=.7 e=.03,.05,.9,.1 d=.8",
        FailTrombone "fail-trombone" "cartoon" "wah-wah sad-trombone"
            "root=200~240; saw lp=900,3 lfo=3,.8 n=0,-1,-2 gap=.35 d=.33 vib=5,.2; saw lp=900,3 lfo=6,1.2 n=-3 at=1.05 e=.05,.2,.8,.3 d=1.1 vib=5.5,.6",
        Drumroll "drumroll" "cartoon" "suspense-roll"
            "snare f=190 k=.09 x=28~34 every=.042 j=1; cymbal f=205 k=1.6 at=1.35; kick f=55 k=.4 at=1.35; room=.45,.18",
        Rimshot "rimshot" "cartoon" "ba-dum-tss joke"
            "tom f=160 k=.22; tom f=110 k=.3 at=.16; kick f=55 k=.3 at=.42; cymbal f=205 k=1.4 at=.42",
        Applause "applause" "cartoon" "clap crowd-clap"
            "clap f=190 k=.09 x=70~90 every=.012~.035 j=5; clap f=190 k=.08 at=.02 x=60 every=.018~.04 j=5 g=.6; room=.5,.25",
        SuspenseSting "suspense-sting" "horror" "reveal shock-sting"
            "saw u=5,12 lp=2600 f=220 trem=13,.7 e=.02,1,.5,.6 d=1.5; saw u=5,12 lp=2600 f=233 trem=13,.7 e=.02,1,.5,.6 d=1.5; saw u=5,12 lp=3000 f=311 trem=13,.7 at=.02 e=.02,.9,.4,.6 d=1.4 g=.7; timpani f=45 k=1.8; room=.85,.35",
        Jumpscare "jumpscare" "horror" "scare screech"
            "saw u=7,70 f=500~800 dr=5 sl=3 trem=23,.4 e=.004,.8,.4,.4 d=1.1; noise hp=2500 e=.002,.6,0,.2 d=.7; boom f=38 k=1.3; room=.8,.32",
        Whisper "whisper" "horror" "ghostly-voice"
            "pink vowel=e e=.1,.2,.5,.15 d=.3~.5 x=4~6 every=.42; pink vowel=u at=.2 e=.15,.3,.3,.2 d=.5 x=3 every=.6 g=.5; room=.85,.45",
        Ghost "ghost" "horror" "spirit wail"
            "sine vowel=o f=300~500 sl=-7 vib=4,1.4 e=.5,.5,.6,.8 d=2; noise bp=800,6 lfo=.8,1 e=.6,.5,.4,.7 d=2 g=.4; room=.95,.5",
        Scream "scream" "horror" "shriek"
            "saw vowel=a f=700~950 sl=-6 vib=14,1 nz=.2 dr=5 e=.03,.5,.6,.25 d=1; room=.7,.3",
        DoorCreak "door-creak" "horror" "creaky-door"
            "saw f=70~140 bp=1100~1800,9 lfo=3,1.5 sl=5 nz=.12 vib=13,2 e=.15,.4,.7,.2 d=1.2; room=.6,.25",
        MusicBoxBroken "music-box-broken" "horror" "creepy-music-box"
            "root=800~950; kalimba n=0,3,7,8,6 gap=.33 k=1.2 j=.6; room=.85,.4",
        CarHorn "car-horn" "vehicle" "honk beep-car"
            "square u=2,9 f=330~440 lp=2200 e=.01,.05,.95,.03 d=.45; square u=2,9 f=415~550 lp=2200 e=.01,.05,.95,.03 d=.45",
        CarStart "car-start" "vehicle" "ignition"
            "saw f=40~55 trem=11,.95 lp=700 dr=3 e=.02,.1,.9,.05 d=.7; saw u=3,25 f=55~70 sl=10 lp=600,1,1,.5 trem=28,.5 dr=3 at=.7 e=.05,.4,.7,.4 d=1.2",
        CarPass "car-pass" "vehicle" "drive-by"
            "saw u=3,18 f=90~120 sl=-5 lp=900 e=.8,.6,0,.4 d=1.6 dr=2; pink bp=900,.6 sweep=-2 e=.8,.6,0,.3 d=1.5 g=.7",
        Skid "skid" "vehicle" "tire screech drift-tyres"
            "saw f=700~950 nz=.45 bp=2000,3 vib=17,.7 e=.04,.6,.6,.3 d=1; noise bp=2600,4 lfo=21,.6 e=.05,.6,.4,.2 d=1",
        Crash "crash" "vehicle" "car-crash collision"
            "noise lp=5000 sweep=-4 e=.001,.6,0,.2 d=.7 dr=3; boom f=45 k=.7; metal f=180~320 k=.9 x=5 every=.03~.09 j=10; glass f=2000~4000 k=.3 x=12 at=.1 every=.02~.05 j=12 g=.4; room=.45,.18",
        Helicopter "helicopter" "vehicle" "chopper rotor"
            "brown lp=500 trem=13,.95 e=.3,.2,.9,.4 d=2.4 dr=3; noise bp=900,1 trem=13,.9 e=.3,.2,.6,.4 d=2.4 g=.4; sine f=420~520 e=.4,.2,.4,.4 d=2.4 g=.12",
        Jet "jet" "vehicle" "airplane flyby"
            "pink bp=700,.8 sweep=2 e=1.2,.8,0,.5 d=2.2; sine f=1800~2400 sl=-7 e=1.1,.8,0,.4 d=2 g=.18; brown lp=400 e=1.2,.8,0,.5 d=2.2",
        TrainHorn "train-horn" "vehicle" "locomotive"
            "saw u=3,7 f=277 lp=1800 e=.08,.2,.9,.3 d=1.5; saw u=3,7 f=330 lp=1800 e=.08,.2,.9,.3 d=1.5; saw u=3,7 f=440 lp=1800 e=.1,.2,.9,.3 d=1.5 g=.7; room=.7,.25",
        Spaceship "spaceship" "vehicle" "thrusters"
            "brown lp=350 e=.4,.3,.9,.6 d=2.2 dr=3; saw u=5,14 f=55~75 lp=500 lfo=3,.8 e=.5,.3,.8,.6 d=2.2; noise bp=2200,3 sweep=1 e=.6,.3,.3,.5 d=2 g=.25; room=.4,.16",
        BikeBell "bike-bell" "vehicle" "bicycle ring-bell"
            "bell f=2100~2500 k=.5 x=2 every=.13; bell f=2600~3000 k=.4 x=2 every=.13 g=.5",
        Drill "drill" "machine" "power-drill"
            "saw f=180~260 fm=3.1,2 nz=.25 bp=2400,.8 trem=55,.3 e=.08,.1,.95,.2 d=1.1",
        Chainsaw "chainsaw" "machine" "saw-machine"
            "saw u=3,30 f=90~130 vib=23,1.5 trem=43,.6 dr=6 nz=.2 lp=3500 e=.15,.2,.9,.3 d=1.3",
        Press "press" "machine" "hydraulic-press factory-press"
            "noise hp=1500 e=.05,.3,.3,.1 d=.45; impact f=50 k=.6 at=.45; metal f=220 k=.7 at=.45 g=.5; room=.6,.22",
        Gears "gears" "machine" "cogs clockwork ratchet"
            "metal f=600~800 k=.06 x=12~16 every=.085; wood f=900 k=.03 at=.04 x=12~16 every=.085 g=.6; saw f=60 lp=400 e=.05,.1,.8,.1 d=1.2 g=.3",
        Steam "steam" "machine" "hiss-steam kettle"
            "noise hp=2500 e=.03,.8,.3,.4 d=1.2; sine f=2200~2600 sl=2 vib=9,.3 breath=.3 e=.5,.3,.7,.2 d=1.1 at=.2 g=.25",
        Printer "printer" "machine" "fax"
            "square lp=2500 f=300~900 d=.05 x=20 every=.065 j=8; noise bp=3000,2 e=.01,.1,.8,.02 d=1.3 trem=15,1 g=.4",
        Elevator "elevator" "machine" "lift"
            "sine f=50~70 e=.2,.2,.8,.3 d=1.2 g=.6; chime f=880 k=1.6 at=1.2; chime f=698 k=1.8 at=1.55; room=.55,.22",
        PhoneRing "phone-ring" "alert" "telephone ringtone"
            "sine f=440 trem=20,1 e=.005,.02,1,.02 d=.4 x=2 every=.55; sine f=480 trem=20,1 e=.005,.02,1,.02 d=.4 x=2 every=.55",
        PhoneVibrate "phone-vibrate" "alert" "buzz-phone haptic"
            "square lp=350 f=110~160 trem=30,.5 e=.01,.02,1,.02 d=.35 x=2~3 every=.55",
        Doorbell "doorbell" "alert" "ding-dong"
            "chime f=640~700 k=1.6; chime f=510~560 k=2.2 at=.5; room=.5,.2",
        TimerDone "timer-done" "alert" "kitchen-timer egg-timer"
            "bell f=1900~2300 k=.25 x=12~16 every=.075",
        AirRaid "air-raid" "alert" "civil-defence"
            "saw u=3,8 f=330~380 vib=.45,9 lp=1800 e=.6,.2,.9,.6 d=4; room=.9,.3",
        Klaxon "klaxon" "alert" "red-alert submarine-dive"
            "saw u=2,15 f=220~280 sl=4 dr=3 lp=2000 e=.04,.1,.85,.08 d=.6 x=3 every=.8; room=.6,.22",
        SchoolBell "school-bell" "alert" "fire-bell"
            "metal f=1100~1300 k=.12 x=34~40 every=.04; bell f=900 k=.2 x=34~40 every=.04 g=.5; room=.45,.18",
        Whistle "whistle" "sports" "referee"
            "sine f=2300~2700 vib=28,1.2 breath=.2 e=.01,.05,.95,.04 d=.5",
        BallKick "ball-kick" "sports" "football soccer"
            "kick f=110~150 k=.14; noise lp=1800 d=.04; wood f=320 k=.05 g=.4",
        BatHit "bat-hit" "sports" "baseball crack-bat"
            "wood f=600~900 k=.11; noise hp=2000 d=.015 dr=4; kick f=130 k=.06; room=.3,.12",
        Bounce "bounce" "sports" "ball-bounce basketball"
            "sine f=110~160 sl=-7 dr=2 d=.12; sine f=120~170 sl=-7 at=.42 d=.1 g=.65; sine f=130~180 sl=-7 at=.72 d=.08 g=.4; sine f=140~190 at=.93 d=.06 g=.25; room=.4,.16",
        Golf "golf" "sports" "club-swing"
            "noise bp=1500,1.5 sweep=2.5 e=.2,.05,0,.02 d=.26; wood f=1800~2200 k=.05 at=.25; noise hp=3000 d=.012 at=.25",
        CrowdCheer "crowd-cheer" "sports" "audience hooray goal-crowd"
            "pink vowel=a u=7,900 e=.3,.6,.7,.8 d=2.4; pink bp=1400,.6 lfo=2.5,.5 e=.4,.5,.7,.8 d=2.4 g=.7; clap f=190 k=.07 x=80 every=.015~.04 j=6 g=.35; room=.8,.35",
        OrchHit "orch-hit" "musical" "stab-hit"
            "saw u=7,20 oct=12,.6 f=130~175 lp=3200 e=.004,.5,0,.3 d=.6 dr=2; timpani f=55~65 k=1.1; cymbal f=205 k=1 g=.4; room=.8,.35",
        HarpGliss "harp-gliss" "musical" "glissando flashback"
            "root=220~300; pluck n=0,2,4,7,9,12,14,16,19,21,24 gap=.045 k=1.6 bright=.6; room=.8,.4",
        Gong "gong" "musical" "dinner-gong"
            "gong f=80~110 k=4.5; gong f=121~160 k=3 g=.4; room=.8,.3",
        Riser "riser" "musical" "build-up tension-rise"
            "noise bp=300,2 sweep=6 e=2.2,.05,1,.05 d=2.3; saw u=7,30 f=110~160 sl=24 lp=500 sweep=4 e=2.2,.05,.9,.05 d=2.3 g=.6; room=.7,.3",
        Braam "braam" "musical" "trailer-hit inception"
            "saw u=7,26 oct=-12,.9 f=49~65 lp=380,1.4,3,1.2 amp=.6 e=.04,2.2,.3,1 d=2.4; boom f=33 k=2; noise lp=900 d=.3; room=.9,.38",
        Logo "logo" "musical" "intro ident startup-jingle"
            "root=300~380; vibraphone n=0,7,12,16 gap=.13 k=1.6; tri u=5,12 at=.52 e=.2,.4,.6,.9 d=1.4 g=.6; glass n=28 at=.55 k=1.2 g=.3; room=.75,.35",
    }
}

/// Random choices shaped by the mood.
struct Design {
    rng: fastrand::Rng,
    mood: Character,
    tracks: Vec<Track>,
    pitch: f64,
    time: f64,
}

impl Design {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.rng.f64() * (hi - lo)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.rng.usize(..items.len())]
    }

    fn hz(&self, hz: f64) -> f64 {
        (hz * self.pitch).clamp(20.0, 15_000.0)
    }

    fn secs(&self, seconds: f64) -> f64 {
        (seconds * self.time).max(0.004)
    }

    fn cutoff(&self, hz: f64) -> f64 {
        (hz * self.mood.brightness).clamp(40.0, 17_000.0)
    }

    fn filter(&self, kind: FilterKind, cutoff: f64, q: f64, sweep: f64) -> Option<Filter> {
        Some(Filter {
            kind,
            cutoff: self.cutoff(cutoff),
            q,
            sweep,
            ..Filter::default()
        })
    }

    /// Adds notes given as (frequency, seconds) played one after another,
    /// with attack, decay, sustain and release shaping each.
    fn layer(
        &mut self,
        start: f64,
        gain: f64,
        notes: &[(f64, f64)],
        adsr: [f64; 4],
        shape: Instrument,
    ) {
        let [attack, decay, sustain, release] = adsr;
        let drive = (shape.drive * self.mood.drive).clamp(1.0, 20.0);
        let notes = notes
            .iter()
            .map(|&(hz, seconds)| format!("{:.2}hz:{:.4}", self.hz(hz), self.secs(seconds)))
            .collect::<Vec<_>>()
            .join(" ");
        self.tracks.push(Track {
            instrument: Instrument {
                attack: attack * self.time,
                decay: self.secs(decay),
                sustain,
                release: self.secs(release),
                drive,
                ..shape
            },
            notes,
            gain,
            start: start.max(0.0) * self.time,
            ..Track::default()
        });
    }

    /// A short burst that gives a sound its attack.
    fn transient(&mut self, start: f64, gain: f64, cutoff: f64, seconds: f64) {
        let filter = self.filter(FilterKind::High, cutoff, 0.8, 0.0);
        self.layer(
            start,
            gain,
            &[(100.0, seconds)],
            [0.001, seconds, 0.0, 0.004],
            Instrument {
                wave: Wave::Noise,
                filter,
                ..Instrument::default()
            },
        );
    }

    /// Filtered noise: the body of impacts, wind and fire.
    fn noise(
        &mut self,
        start: f64,
        gain: f64,
        wave: Wave,
        filter: (FilterKind, f64, f64, f64),
        adsr: [f64; 4],
        seconds: f64,
    ) {
        let (kind, cutoff, q, sweep) = filter;
        let filter = self.filter(kind, cutoff, q, sweep);
        self.layer(
            start,
            gain,
            &[(100.0, seconds)],
            adsr,
            Instrument {
                wave,
                filter,
                ..Instrument::default()
            },
        );
    }

    /// A low sine that falls, for weight.
    fn thump(&mut self, start: f64, gain: f64, hz: f64, seconds: f64) {
        self.layer(
            start,
            gain,
            &[(hz, seconds)],
            [0.002, seconds, 0.0, 0.03],
            Instrument {
                slide: -20.0,
                drive: 1.6,
                ..Instrument::default()
            },
        );
    }

    fn struck(&mut self, start: f64, gain: f64, material: Material, hz: f64, ring: f64) {
        let ring = self.secs(ring);
        self.layer(
            start,
            gain,
            &[(hz, 0.05)],
            [0.001, ring, 1.0, ring],
            Instrument {
                wave: Wave::Modal,
                material,
                bright: (0.6 * self.mood.brightness).clamp(0.0, 1.0),
                ..Instrument::default()
            },
        );
        // The modal decay is the ring time itself, not scaled twice.
        if let Some(track) = self.tracks.last_mut() {
            track.instrument.decay = ring;
        }
    }

    fn drum(&mut self, start: f64, gain: f64, kind: Drum, hz: f64, decay: f64) {
        let decay = self.secs(decay);
        let instrument = drum(kind, decay, 0.5);
        self.tracks.push(Track {
            instrument,
            notes: format!("{:.2}hz:0.05", self.hz(hz)),
            gain,
            start: start * self.time,
            ..Track::default()
        });
    }
}

/// One `;`-separated layer of a recipe.
fn layer_from(d: &mut Design, text: &str, root: f64) {
    let value = |d: &mut Design, key: &str, default: f64| {
        spec::get(text, key).map_or(default, |v| spec::number(v, || d.rng.f64()))
    };
    let hz = value(d, "f", root);
    let gain = value(d, "g", 1.0);
    let start = value(d, "at", 0.0);
    let count = value(d, "x", 1.0).round().max(1.0) as usize;
    let rise = value(d, "rise", 0.0);
    let jitter = value(d, "j", 0.0);
    let steps: Vec<f64> = spec::get(text, "n").map_or_else(
        || vec![0.0],
        |v| {
            v.split(',')
                .map(|n| spec::number(n, || d.rng.f64()))
                .collect()
        },
    );
    let gap = value(d, "gap", 0.08);
    let seconds = value(d, "d", 0.1);
    let mut shape = from_spec(text, &mut || d.rng.f64());
    let struck = matches!(shape.wave, Wave::Modal | Wave::Pluck | Wave::Drum);
    if spec::get(text, "e").is_none() && spec::get(text, "k").is_none() {
        let attack = if shape.wave == Wave::Sine {
            0.004
        } else {
            0.002
        };
        (shape.attack, shape.decay, shape.sustain) = (attack, seconds, 0.0);
        shape.release = 0.02;
    }
    // Struck sounds ring for their decay; the others are held for `d`.
    let held = if struck { 0.05 } else { seconds };
    shape.attack = (shape.attack * d.time).min(30.0);
    shape.decay = (shape.decay * d.time).min(30.0);
    shape.release = (shape.release * d.time).min(30.0);
    shape.drive = (shape.drive * d.mood.drive.sqrt()).clamp(1.0, 20.0);
    shape.bright = (shape.bright * d.mood.brightness).clamp(0.0, 1.0);
    if let Some(filter) = &mut shape.filter {
        filter.cutoff = (filter.cutoff * d.mood.brightness).clamp(40.0, 17_000.0);
    }
    let every = spec::get(text, "every").unwrap_or("0.1");
    let mut at = start;
    for repeat in 0..count {
        let bend = rise * repeat as f64 + jitter * (d.rng.f64() - 0.5);
        for (i, step) in steps.iter().enumerate() {
            let pitch = d.hz(hz * 2f64.powf((step + bend) / 12.0));
            let length = d.secs(if steps.len() > 1 { gap } else { held });
            let when = at + i as f64 * gap;
            d.tracks.push(Track {
                instrument: shape.clone(),
                notes: format!("{pitch:.2}hz:{length:.4}"),
                gain,
                start: when.max(0.0) * d.time,
                ..Track::default()
            });
        }
        at += spec::number(every, || d.rng.f64());
    }
}

/// Place a group of related layers relative to one physical event.
fn detail(d: &mut Design, at: f64, pan: f64, text: &str) {
    let first = d.tracks.len();
    for part in text.split(';') {
        layer_from(d, part.trim(), 440.0);
    }
    for track in &mut d.tracks[first..] {
        track.start += at * d.time;
        track.pan = pan;
    }
}

/// The crack is over before the pressure wave reaches full strength.
/// Keep the low end centred; the reports bouncing back from nearby surfaces
/// have separate delays and lose their top end with distance.
fn gunshot(d: &mut Design, kind: Kind) -> (Option<Reverb>, Option<Echo>) {
    use Kind::*;
    // Fundamental, body decay, blast bandwidth, report duration and room size.
    let (base, ring, edge, tail, room) = match kind {
        Pistol => (76.0, 0.34, 3900.0, 0.155, 0.31),
        Rifle => (81.0, 0.34, 4900.0, 0.192, 0.42),
        Shotgun => (63.0, 0.63, 2550.0, 0.41, 0.54),
        Sniper => (68.0, 0.68, 5800.0, 0.48, 0.81),
        Machinegun => (91.0, 0.22, 4100.0, 0.121, 0.35),
        Cannon => (43.0, 1.45, 1750.0, 1.15, 0.85),
        _ => unreachable!("only firearm designs"),
    };
    let automatic = kind == Machinegun;
    let shots = if automatic { d.rng.usize(8..13) } else { 1 };
    let spacing = d.range(0.072, 0.096);
    let side = d.pick(&[-1.0, 1.]);
    let mut at = 0.0;
    for n in 0..shots {
        let weight = if n == 0 { 1.0 } else { d.range(0.81, 1.02) };
        let hz = base * d.range(0.92, 1.07);
        let bite = edge * d.range(0.8, 1.18);
        let core = d.tracks.len();
        let pressure = match kind {
            Pistol => 1.92,
            Rifle | Machinegun => 1.57,
            _ => 1.17,
        };
        // Fast, dry fracture and a noisy midrange pulse for small speakers.
        d.noise(
            at,
            1.98,
            Wave::Noise,
            (FilterKind::Band, bite, 0.74, -1.3),
            [0.00024, 0.022, 0.0, 0.004],
            0.024,
        );
        d.noise(
            at + 0.001,
            2.43,
            Wave::Noise,
            (FilterKind::Band, bite * 0.29, 0.92, -2.8),
            [0.001, tail * 0.54, 0.0, 0.022],
            tail * 0.54,
        );
        if matches!(kind, Shotgun | Sniper | Cannon) {
            // The long bass pulse would otherwise hide the brief tearing sound.
            d.noise(
                at + 0.004,
                1.52,
                Wave::Noise,
                (FilterKind::Band, 3750.0, 1.05, -1.4),
                [0.00036, 0.046, 0.0, 0.008],
                0.05,
            );
        }
        d.drum(at + 0.002, pressure, Drum::Boom, hz, ring);
        d.layer(
            at + 0.006,
            0.66,
            &[(hz * 1.62, ring * 0.52)],
            [0.002, ring * 0.5, 0.0, 0.035],
            Instrument {
                slide: -8.0,
                drive: 2.7,
                ..osc(Wave::Sine)
            },
        );
        for track in &mut d.tracks[core..] {
            track.gain *= weight;
            track.instrument.send = 0.17;
        }
        let return_time = d.range(0.014, 0.032);
        for (start, pan, cutoff, gain) in [
            (return_time, -0.66, 1750.0, 0.76),
            (return_time * 1.84, 0.78, 910.0, 0.64),
        ] {
            d.noise(
                at + start,
                gain * weight,
                Wave::Noise,
                (FilterKind::Low, cutoff, 0.86, -2.4),
                [0.003, tail * 0.6, 0.14, tail * 0.43],
                tail * 0.72,
            );
            if let Some(reflection) = d.tracks.last_mut() {
                reflection.pan = pan * side;
            }
        }
        if automatic {
            detail(
                d,
                at + 0.032,
                side * 0.26,
                "metal f=770~1200 k=.036 g=.19; noise bp=2600,2 d=.016 g=.26",
            );
            at += spacing * d.range(0.96, 1.04);
        }
    }
    match kind {
        Pistol => {
            detail(
                d, 0.039, side * 0.32,
                "metal f=920~1280 k=.072 g=.23; wood f=420 k=.05 at=.012 g=.32",
            )
        }
        Rifle => {
            detail(
                d, 0.025, side * 0.25,
                "noise hp=2900 e=.0003,.027,0,.006 d=.03 g=.48; metal f=665~830 k=.087 g=.25",
            )
        }
        Shotgun => {
            detail(
                d, 0.012, -side * 0.35,
                "noise lp=4200,1,1,.01 sweep=-4 d=.19 dr=2 g=.65; pink bp=560,1.4 d=.32 g=.66",
            );
            detail(
                d, 0.47, side * 0.35,
                "metal f=510 k=.054 g=.45; noise bp=2100,2 sweep=-1 e=.013,.07,.21,.02 d=.12 g=.45; wood f=230 k=.06 at=.148 g=.49; metal f=794 k=.075 at=.155 g=.42",
            );
        }
        Sniper => {
            detail(
                d, 0.09, side * 0.76,
                "noise bp=3300,1.1 sweep=-2 e=.002,.16,0,.06 d=.19 g=.49; pink bp=750,1.2 e=.02,.28,0,.09 d=.31 at=.17 g=.53",
            )
        }
        Cannon => {
            detail(
                d, 0.04, -side * 0.23,
                "brown lp=600 sweep=-2 e=.02,.5,.35,.6 d=.76 dr=2 g=1.1; impact f=48 k=1.2 at=.07 g=.68; pink bp=580,.8 sweep=-2 e=.02,.32,.22,.45 d=.7 g=.71",
            )
        }
        _ => {}
    }
    let echo = (kind == Sniper).then_some(Echo {
        beats: 0.33,
        feedback: 0.31,
        mix: 0.17,
    });
    (
        Some(Reverb {
            room,
            mix: 0.07 + 0.21 * room,
            damp: 0.55,
        }),
        echo,
    )
}

/// Separate contact, compression and rebound so the hit reads on both
/// headphones and speakers that cannot reproduce the fundamental.
fn impact(d: &mut Design, at: f64, weight: f64, hz: f64, ring: f64) {
    let start = d.tracks.len();
    let root = hz * d.range(0.91, 1.08);
    d.noise(
        at,
        0.92 * weight,
        Wave::Noise,
        (FilterKind::Band, 2450.0, 0.8, -1.8),
        [0.00035, 0.029, 0.0, 0.006],
        0.032,
    );
    d.drum(at + 0.003, weight, Drum::Boom, root, ring);
    d.noise(
        at + 0.009,
        1.25 * weight,
        Wave::Noise,
        (FilterKind::Band, 490.0, 1.05, -1.6),
        [0.002, ring * 0.39, 0.0, 0.02],
        ring * 0.4,
    );
    for track in &mut d.tracks[start..] {
        track.instrument.send = 0.21;
    }
}

/// Give the secondary layers their own location and attack. A centred
/// fundamental keeps the hit intact when stereo is folded down to mono.
fn place_layers(d: &mut Design, kind: Kind) {
    let width = match kind.group() {
        "ui" | "alert" => 0.09,
        "magic" | "scifi" | "horror" => 0.48,
        "foley" | "creature" | "movement" => 0.31,
        _ => 0.24,
    };
    let mut position = d.pick(&[-1.0, 1.]);
    for (index, track) in d.tracks.iter_mut().enumerate() {
        let i = &mut track.instrument;
        let textured = matches!(i.wave, Wave::Pink | Wave::Brown | Wave::Noise);
        if index > 0
            && track.pan == 0.
            && i.wave != Wave::Drum
            && (textured || track.start > 0.0 || i.wave == Wave::Modal)
        {
            track.pan = position * width * (0.55 + 0.45 * d.rng.f64());
            position = -position;
        }
        if matches!(i.wave, Wave::Sine | Wave::Triangle)
            && i.attack <= 0.01
            && i.fm_depth == 0.
            && i.ring == 0.
        {
            // A brief overtone gives simple electronic cues a defined onset
            // without turning the sustained tone into a buzz.
            i.fm_ratio = 2.;
            i.fm_depth = 0.16 + 0.15 * d.rng.f64();
            i.fm_decay = 0.012;
        }
        if textured {
            // Let the initial grit through before the filter settles.
            if let Some(f) = &mut i.filter {
                if f.kind != FilterKind::High && f.env == 0.0 && i.attack <= 0.012 {
                    f.env = if f.kind == FilterKind::Band {
                        0.48
                    } else {
                        1.18
                    };
                    f.env_decay = 0.011 + 0.017 * d.rng.f64();
                }
            }
        }
        if i.wave == Wave::Modal && i.attack <= 0.004 {
            i.attack *= 0.53;
            i.bright = (i.bright * 1.18).min(1.0);
        }
    }
}

/// Small secondary sounds follow the action, including delayed contacts
/// after a swing, charge or throw.
fn accents(d: &mut Design, kind: Kind) {
    use Kind::*;
    let side = d.pick(&[-1.0, 1.]);
    match kind {
        Punch | Hit => {
            impact(d, 0.0, 0.98, 89.0, 0.31);
            detail(
                d, 0.016, side * 0.23,
                "pink bp=860,1.2 sweep=-1.8 d=.094 g=.54; wood f=244~344 k=.056 g=.34",
            );
        }
        KickHit | Land | BallKick => impact(d, 0.0, 1.2, 68.0, 0.44),
        Knife => impact(d, 0.1, 0.78, 118.0, 0.18),
        Axe => {
            impact(d, 0.16, 1.25, 73.0, 0.45);
            detail(
                d, 0.185, -0.46 * side,
                "wood f=320~670 k=.08 x=4 every=.015~.039 j=8 g=.24",
            );
        }
        Hammer => {
            impact(d, 0.2, 1.56, 63.0, 0.68);
            detail(
                d, 0.21, 0.34 * side,
                "metal f=530~640 k=.21 g=.28; pink bp=1100,1.2 sweep=-2 d=.16 g=.68",
            );
        }
        Sword => {
            detail(
                d, 0.015, -side * 0.55,
                "pink bp=640,1.4 sweep=3.1 e=.06,.07,0,.026 d=.14 g=.78",
            );
            let contact = d.tracks.iter().find(|t| t.instrument.wave == Wave::Modal).map_or(0.13, |t| t.start / d.time);
            impact(d, contact, 0.46, 166.0, 0.19);
            detail(
                d, contact + 0.007, side * 0.46,
                "bar f=1640~2100 k=.28 g=.23; noise bp=4100,2 sweep=-1 d=.067 g=.44",
            );
        }
        SwordClash | MetalClang | Block => {
            impact(d, 0.0, 0.81, 136.0, 0.27);
            detail(
                d, 0.018, side * 0.47,
                "metal f=530~780 k=.43 g=.34; noise bp=4200,1.4 sweep=-2 d=.095 g=.33",
            );
        }
        ArrowHit | Crossbow => impact(d, 0.0, 0.68, 117.0, 0.21),
        Bow => {
            detail(
                d, 0.012, side * 0.28,
                "wood f=185~223 k=.11 g=.58; pink bp=940,1.8 sweep=2 e=.009,.076,0,.08 d=.12 g=.45",
            )
        }
        Reload => {
            detail(
                d, 0.12, side * 0.24,
                "metal f=1250~1580 k=.04 g=.26; wood f=182 k=.052 at=.26 g=.56; noise bp=2400,1.3 d=.027 at=.304 g=.52",
            )
        }
        EmptyClick => {
            detail(
                d, 0.006, 0.0,
                "wood f=380~515 k=.04,.026 g=.42; noise bp=1400,1.6 d=.013 g=.33",
            )
        }
        Unsheathe => {
            detail(
                d, 0.0, -0.35 * side,
                "wood f=325 k=.065 g=.48; metal f=730 k=.083 g=.27; noise bp=4200,2 sweep=-1 e=.003,.15,0,.065 d=.17 g=.43",
            )
        }
        Whip => {
            detail(
                d, 0.21, side * 0.34,
                "noise bp=1400,.85 sweep=-2 d=.07 g=1.25; wood f=310 k=.053 g=.39",
            )
        }
        Explosion | BigExplosion | Grenade | Fireball | Lightning | Shockwave | Thunder => {
            let at = match kind {
                Grenade | Fireball => 0.7,
                Lightning => 0.05,
                _ => 0.0,
            };
            let large = matches!(kind, BigExplosion | Thunder | Shockwave);
            impact(d, at, 1.18, if large { 58.0 } else { 77.0 }, if large { 0.92 } else { 0.48 });
            detail(
                d, at + 0.018, side * 0.61,
                "noise bp=1800,1.2 sweep=-3 e=.001,.18,0,.05 d=.19 g=1.15; pink bp=490,.8 sweep=-1.4 e=.01,.36,.1,.38 d=.48 g=.87",
            );
            detail(
                d, at + 0.086, -side * 0.72,
                "brown lp=840 sweep=-1 e=.015,.37,.2,.49 d=.5 g=.83; noise bp=3200,1.4 d=.09 g=.51",
            );
        }
        Blaster | Plasma | Photon | Laser | ReleaseBlast | Railgun | Rocket => {
            let at = if kind == Railgun { 0.4 } else { 0.0 };
            let root = if matches!(kind, Laser | Photon) { 112.0 } else { 74.0 };
            impact(d, at, 0.83, root, 0.36);
            detail(
                d, at + 0.012, -side * 0.42,
                "pink bp=2700,2 sweep=-3 e=.001,.09,0,.018 d=.1 g=.49; sine fm=2.81,3,.04 f=290~430 sl=-19 d=.11 g=.27",
            );
        }
        Step => {
            detail(
                d, 0.003, side * 0.11,
                "wood f=116~158 k=.074,.04 g=.29; pink hp=2700 e=.009,.09,0,.018 d=.1 g=.14",
            )
        }
        WoodBreak | RockBreak | GlassBreak | Crash | BatHit => impact(d, 0.0, 0.86, 88.0, 0.32),
        Press => impact(d, 0.45, 1.0, 77.0, 0.42),
        CarStart => {
            detail(
                d, 0.68, side * 0.21,
                "wood f=145~170 k=.094 g=.36; brown bp=360,1.4 trem=33,.68 e=.019,.26,.52,.18 d=.73 g=.67",
            )
        }
        Engine | Helicopter | Jet => {
            detail(
                d, 0.015, side * 0.32,
                "brown bp=210~320,.85 sweep=1.3 trem=22~39,.62 e=.076,.21,.61,.19 d=.8 g=.54; pink bp=1450,1.4 sweep=1.7 e=.21,.13,.48,.2 d=.8 g=.29",
            )
        }
        Dragon | Roar | Monster | Growl => {
            detail(
                d, 0.018, -side * 0.25,
                "pink vowel=o bp=640,1.2 trem=36,.7 e=.04,.22,.55,.23 d=.65 g=.56; tri f=75~96 dr=3 lp=370 sl=-7 vib=29,1.4 e=.024,.24,.4,.32 d=.7 g=.39",
            )
        }
        Dash | Whoosh | Slide => {
            detail(
                d, 0.008, -side * 0.56,
                "pink bp=420,1.5 sweep=2.5 e=.075,.133,0,.034 d=.21 g=.75",
            )
        }
        Jump => {
            detail(
                d, 0.002, 0.0,
                "noise bp=1600,1.4 sweep=1.5 d=.045 g=.37; wood f=160~230 k=.056,.025 g=.31",
            )
        }
        Door => {
            if let Some(latch)=d.tracks.iter().find(|t|t.instrument.wave==Wave::Modal) {
                detail(
                    d, latch.start/d.time + 0.01, side * 0.27,
                    "wood f=102~140 k=.12 g=.51; metal f=940~1260 k=.066 at=.035 g=.19",
                );
            }
        }
        Lock | Camera | Drawer | Elevator => {
            detail(
                d, 0.007, -side * 0.23,
                "wood f=320~420 k=.035,.023 g=.32; metal f=1320~1460 k=.054,.03 at=.023 g=.18",
            )
        }
        Flamethrower => {
            detail(
                d, 0.0, side * 0.15,
                "noise bp=2300,1 sweep=-3 e=.002,.17,0,.04 d=.17 g=.85; boom f=87 k=.35 g=.63",
            )
        }
        Charge | Teleport | Warp => {
            detail(
                d, 0.0, side * 0.33,
                "pink bp=420,1.8 sweep=3.2 trem=11,.41 e=.06,.26,.4,.17 d=.53 g=.57",
            )
        }
        Whistle | Bird | Owl | Wolf | Breath => {
            detail(
                d, 0.0, -side * 0.25,
                "pink bp=1800~2600,1.5 sweep=-1.6 e=.014,.17,.12,.09 d=.24 g=.16",
            )
        }
        Click | Toggle | Tick => {
            detail(d,0.0015,0.0,
                "wood f=315~485 k=.027,.012 g=.19; noise bp=3100,1.2 e=.0004,.008,0,.002 d=.009 g=.18");
        }
        Confirm | Notify | Message | Select | Coin | Collect | Gem | KeyPickup => {
            detail(d,0.001,side*0.12,
                "pink bp=3500,1.7 sweep=-1.4 e=.0006,.023,0,.005 d=.026 g=.18");
        }
        Splash | Swim => {
            detail(d,0.042,-side*0.53,
                "brown bp=380,1.25 sweep=1.3 e=.014,.11,.26,.083 d=.15 g=.46; noise hp=3300 e=.02,.13,0,.075 d=.16 g=.23");
        }
        Bubble | Drop => {
            detail(d,0.005,side*0.16,
                "pink bp=970,1.8 sweep=2.3 e=.001,.038,0,.013 d=.04 g=.37");
        }
        WarHorn | WarDrums => {
            detail(d,0.003,side*0.21,
                "brown bp=325,1.3 sweep=-1 e=.014,.18,.33,.21 d=.54 g=.32");
        }
        _ => {}
    }
}

/// Builds an effect written as a recipe: `|` separates designs, `;` layers.
fn recipe(d: &mut Design, text: &str) -> (Option<Reverb>, Option<Echo>) {
    let designs: Vec<&str> = text.split('|').collect();
    let design = designs[d.rng.usize(..designs.len())];
    let (mut root, mut reverb, mut echo) = (440.0, None, None);
    for part in design.split(';').map(str::trim) {
        let values =
            |v: &str| -> Vec<f64> { v.split(',').map(|n| spec::number(n, || 0.5)).collect() };
        if let Some(v) = part.strip_prefix("root=") {
            root = spec::number(v, || d.rng.f64());
        } else if let Some(v) = part.strip_prefix("room=") {
            let v = values(v);
            reverb = Some(Reverb {
                room: v[0],
                mix: v[1],
                damp: 0.45,
            });
        } else if let Some(v) = part.strip_prefix("echo=") {
            let v = values(v);
            echo = Some(Echo {
                beats: v[0],
                feedback: v[1],
                mix: v[2],
            });
        } else {
            layer_from(d, part, root);
        }
    }
    (reverb, echo)
}

fn osc(wave: Wave) -> Instrument {
    Instrument {
        wave,
        ..Instrument::default()
    }
}

/// Semitones above `root`.
fn up(root: f64, semitones: i32) -> f64 {
    root * 2f64.powf(f64::from(semitones) / 12.0)
}

#[allow(clippy::too_many_lines)]
fn build(d: &mut Design, kind: Kind) -> (Option<Reverb>, Option<Echo>) {
    use FilterKind::{Band, High, Low};
    let variant = d.rng.usize(..3);
    let room = |room, mix| {
        Some(Reverb {
            room,
            mix,
            damp: 0.45,
        })
    };
    let echo = |beats, feedback, mix| {
        Some(Echo {
            beats,
            feedback,
            mix,
        })
    };
    match kind {
        Kind::Confirm => {
            let root = d.range(480.0, 700.0);
            let interval = d.pick(&[5, 7, 12, 4]);
            let notes = [(root, 0.07), (up(root, interval), 0.12)];
            match variant {
                0 => d.layer(0.0, 1.0, &notes, [0.004, 0.06, 0.5, 0.14], osc(Wave::Sine)),
                1 => {
                    d.struck(0.0, 0.8, Material::Marimba, root, 0.3);
                    d.struck(0.08, 1.0, Material::Marimba, up(root, interval), 0.45);
                }
                _ => {
                    let filter = d.filter(Low, 3500.0, 0.9, 0.0);
                    let shape = Instrument {
                        filter,
                        ..osc(Wave::Square)
                    };
                    d.layer(0.0, 0.7, &notes, [0.003, 0.05, 0.4, 0.1], shape);
                }
            }
            (room(0.2, 0.1), None)
        }
        Kind::Error => {
            let root = d.range(150.0, 230.0);
            let fall = d.pick(&[-1, -5, -6]);
            let filter = d.filter(Low, 1700.0, 0.9, 0.0);
            let wave = [Wave::Square, Wave::Saw, Wave::Triangle][variant];
            let shape = Instrument {
                filter,
                drive: d.range(1.4, 2.4),
                unison: 2,
                detune: d.range(10.0, 35.0),
                ..osc(wave)
            };
            let gap = d.range(0.08, 0.11);
            d.layer(
                0.0,
                1.0,
                &[(root, gap)],
                [0.004, 0.04, 0.7, 0.03],
                shape.clone(),
            );
            d.layer(
                gap + 0.04,
                1.0,
                &[(up(root, fall), 0.17)],
                [0.004, 0.05, 0.65, 0.08],
                shape,
            );
            (None, None)
        }
        Kind::Click => {
            match variant {
                0 => {
                    let hz = d.range(1100.0, 1900.0);
                    let shape = Instrument {
                        slide: -12.0,
                        ..osc(Wave::Triangle)
                    };
                    d.layer(0.0, 1.0, &[(hz, 0.018)], [0.001, 0.018, 0.0, 0.005], shape);
                }
                1 => {
                    let hz = d.range(700.0, 1300.0);
                    d.struck(0.0, 1.0, Material::Wood, hz, 0.06);
                }
                _ => {
                    let cutoff = d.range(2500.0, 5000.0);
                    d.transient(0.0, 1.0, cutoff, 0.012);
                    let hz = d.range(300.0, 500.0);
                    d.thump(0.0, 0.5, hz, 0.02);
                }
            }
            (None, None)
        }
        Kind::Hover => {
            let hz = d.range(900.0, 2200.0);
            let shape = Instrument {
                slide: d.pick(&[-3.0, 2.0, 5.0]),
                ..osc(Wave::Sine)
            };
            d.layer(0.0, 1.0, &[(hz, 0.03)], [0.006, 0.025, 0.0, 0.015], shape);
            (room(0.15, 0.08), None)
        }
        Kind::Notify => {
            let root = d.range(600.0, 900.0);
            let material = [Material::Vibraphone, Material::Glass, Material::Kalimba][variant];
            let steps = d.pick(&[[0, 4, 7], [0, 7, 12], [7, 4, 12], [12, 7, 11]]);
            let gap = d.range(0.09, 0.14);
            for (i, step) in steps.into_iter().enumerate() {
                d.struck(i as f64 * gap, 0.8, material, up(root, step), 0.7);
            }
            (room(0.45, 0.2), None)
        }
        Kind::Alarm => {
            let root = d.range(500.0, 900.0);
            let other = up(root, d.pick(&[-6, -4, 5, 6]));
            let filter = d.filter(Low, 3800.0, 1.0, 0.0);
            let shape = Instrument {
                filter,
                unison: 2,
                detune: 14.0,
                ..osc([Wave::Square, Wave::Saw, Wave::Square][variant])
            };
            let beat = d.range(0.13, 0.24);
            let notes: Vec<_> = (0..6)
                .map(|i| (if i % 2 == 0 { root } else { other }, beat))
                .collect();
            d.layer(0.0, 1.0, &notes, [0.008, 0.02, 0.85, 0.03], shape);
            (room(0.3, 0.12), None)
        }
        Kind::Coin => {
            let root = d.range(850.0, 1150.0);
            let second = up(root, d.pick(&[5, 7, 4]));
            match variant {
                0 => {
                    let shape = Instrument {
                        duty: d.range(0.3, 0.5),
                        ..osc(Wave::Square)
                    };
                    d.layer(
                        0.0,
                        0.8,
                        &[(root, 0.065), (second, 0.17)],
                        [0.002, 0.06, 0.55, 0.16],
                        shape,
                    );
                }
                1 => {
                    d.struck(0.0, 0.7, Material::Glass, root, 0.3);
                    d.struck(0.07, 1.0, Material::Glass, second, 0.6);
                }
                _ => {
                    d.transient(0.0, 0.25, 6000.0, 0.012);
                    d.struck(0.0, 0.9, Material::Metal, root * 1.6, 0.25);
                    d.struck(0.05, 0.8, Material::Bell, second, 0.5);
                }
            }
            (room(0.25, 0.1), None)
        }
        Kind::Powerup => {
            let root = d.range(220.0, 330.0);
            let chord = d.pick(&[[0, 4, 7], [0, 5, 9], [0, 3, 7], [0, 4, 9]]);
            let step = d.range(0.045, 0.07);
            let notes: Vec<_> = (0..3)
                .flat_map(|octave| chord.map(|c| (up(root, c + 12 * octave), step)))
                .collect();
            let shape = match variant {
                0 => Instrument {
                    duty: 0.3,
                    ..osc(Wave::Square)
                },
                1 => osc(Wave::Triangle),
                _ => Instrument {
                    unison: 3,
                    detune: 12.0,
                    filter: d.filter(Low, 2500.0, 1.5, 1.5),
                    ..osc(Wave::Saw)
                },
            };
            let shape = Instrument {
                vibrato_rate: 13.0,
                vibrato_depth: d.range(0.05, 0.3),
                ..shape
            };
            d.layer(0.0, 0.9, &notes, [0.004, 0.04, 0.65, 0.1], shape);
            (room(0.35, 0.15), echo(0.11, 0.3, 0.18))
        }
        Kind::Levelup => {
            let root = d.range(330.0, 440.0);
            let lead = [Material::Marimba, Material::Bell, Material::Kalimba][variant];
            let tune = d.pick(&[[0, 4, 7, 12], [0, 7, 9, 12], [-5, 0, 4, 7]]);
            let gap = d.range(0.1, 0.14);
            for (i, step) in tune.into_iter().enumerate() {
                d.struck(i as f64 * gap, 0.7, lead, up(root, step + 12), 0.6);
            }
            let filter = d.filter(Low, 2200.0, 0.8, 0.8);
            let brass = Instrument {
                unison: 3,
                detune: 11.0,
                filter,
                ..osc(Wave::Saw)
            };
            for step in [0, 4, 7] {
                d.layer(
                    4.0 * gap,
                    0.3,
                    &[(up(root, tune[3] + step - 12), 0.45)],
                    [0.02, 0.15, 0.75, 0.4],
                    brass.clone(),
                );
            }
            (room(0.55, 0.22), None)
        }
        Kind::Heal => {
            let root = d.range(380.0, 520.0);
            let steps = d.pick(&[[0, 4, 7, 11], [0, 2, 7, 9], [0, 5, 7, 12]]);
            for (i, step) in steps.into_iter().enumerate() {
                d.layer(
                    i as f64 * 0.09,
                    0.45,
                    &[(up(root, step), 0.35)],
                    [0.08, 0.2, 0.6, 0.5],
                    Instrument {
                        unison: 3,
                        detune: 9.0,
                        fm_ratio: f64::from(u8::from(variant == 1)) * 2.0,
                        fm_depth: f64::from(u8::from(variant == 1)) * 0.7,
                        vibrato_rate: 5.0,
                        vibrato_depth: 0.15,
                        ..osc(if variant == 2 {
                            Wave::Triangle
                        } else {
                            Wave::Sine
                        })
                    },
                );
            }
            d.noise(
                0.0,
                0.1,
                Wave::Noise,
                (High, 6000.0, 0.7, 0.8),
                [0.3, 0.2, 0.4, 0.4],
                0.5,
            );
            (room(0.7, 0.3), None)
        }
        Kind::Magic => {
            let root = d.range(600.0, 1000.0);
            let scale = d.pick(&[[0, 2, 4, 7, 9], [0, 2, 4, 6, 7], [0, 1, 5, 7, 8]]);
            let count = d.rng.usize(7..13);
            let material = [Material::Glass, Material::Bell, Material::Vibraphone][variant];
            for i in 0..count {
                let step = scale[d.rng.usize(..5)] + 12 * (i as i32 / 5);
                let at = i as f64 * d.range(0.035, 0.07);
                let gain = d.range(0.3, 0.6);
                d.struck(at, gain, material, up(root, step), 0.6);
            }
            let sweep = d.range(1.5, 3.0);
            d.noise(
                0.0,
                0.25,
                Wave::Pink,
                (Band, 900.0, 3.0, sweep),
                [0.2, 0.1, 0.8, 0.4],
                0.45,
            );
            (room(0.75, 0.3), echo(0.13, 0.35, 0.2))
        }
        Kind::Teleport => {
            let root = d.range(150.0, 280.0);
            let filter = d.filter(Low, 1800.0, 3.0, 2.0);
            let rise = d.pick(&[24.0, 36.0, -30.0]);
            let r1 = d.pick(&[0.5, 1.5, 3.01]);
            let r2 = d.range(1.0, 4.0);
            let r3 = d.range(16.0, 34.0);
            d.layer(
                0.0,
                0.8,
                &[(root, 0.55)],
                [0.15, 0.1, 0.8, 0.2],
                Instrument {
                    slide: rise,
                    fm_ratio: r1,
                    fm_depth: r2,
                    tremolo_rate: r3,
                    tremolo_depth: 0.8,
                    filter,
                    unison: 3,
                    detune: 25.0,
                    ..osc([Wave::Sine, Wave::Saw, Wave::Triangle][variant])
                },
            );
            d.noise(
                0.05,
                0.35,
                Wave::Noise,
                (Band, 700.0, 4.0, 3.5),
                [0.3, 0.1, 0.7, 0.2],
                0.5,
            );
            d.thump(0.56, 0.7, 110.0, 0.2);
            (room(0.6, 0.25), echo(0.09, 0.45, 0.2))
        }
        Kind::Jump => {
            let root = d.range(160.0, 300.0);
            let shape = Instrument {
                slide: d.range(12.0, 24.0),
                duty: 0.3,
                ..osc([Wave::Triangle, Wave::Square, Wave::Sine][variant])
            };
            let length = d.range(0.13, 0.22);
            d.layer(0.0, 1.0, &[(root, length)], [0.006, 0.08, 0.5, 0.08], shape);
            d.noise(
                0.0,
                0.18,
                Wave::Noise,
                (Band, 1400.0, 1.0, 1.5),
                [0.01, 0.07, 0.0, 0.02],
                0.09,
            );
            (None, None)
        }
        Kind::Land => {
            let low = d.range(75.0, 130.0);
            d.thump(0.0, 1.0, low, 0.16);
            let cutoff = [1800.0, 900.0, 3500.0][variant];
            d.noise(
                0.0,
                0.6,
                Wave::Pink,
                (Low, cutoff, 0.7, -2.0),
                [0.002, 0.11, 0.0, 0.05],
                0.12,
            );
            (room(0.2, 0.1), None)
        }
        Kind::Step => {
            // Gravel, wood or grass: a heel followed by a softer toe.
            let (cutoff, q) = [(2600.0, 0.9), (700.0, 2.0), (4200.0, 0.6)][variant];
            let toe = d.range(0.055, 0.09);
            for (start, gain) in [(0.0, 1.0), (toe, 0.55)] {
                let tuned = cutoff * d.range(0.8, 1.25);
                d.noise(
                    start,
                    gain,
                    Wave::Pink,
                    (Band, tuned, q, -0.5),
                    [0.002, 0.05, 0.0, 0.02],
                    0.055,
                );
            }
            if variant == 1 {
                let hz = d.range(180.0, 260.0);
                d.struck(0.0, 0.4, Material::Wood, hz, 0.09);
            } else {
                let hz = d.range(70.0, 100.0);
                d.thump(0.0, 0.35, hz, 0.05);
            }
            (room(0.15, 0.08), None)
        }
        Kind::Door => {
            // A creak (slow stick-slip pulses), then the latch.
            let hz = d.range(38.0, 75.0);
            let filter = d.filter(Band, [900.0, 1400.0, 600.0][variant], 6.0, 0.7);
            let r4 = d.range(-5.0, 7.0);
            let r5 = d.range(3.0, 6.0);
            d.layer(
                0.0,
                0.7,
                &[(hz, 0.55)],
                [0.1, 0.1, 0.8, 0.1],
                Instrument {
                    slide: r4,
                    vibrato_rate: r5,
                    vibrato_depth: 2.0,
                    filter,
                    drive: 2.0,
                    ..osc(Wave::Saw)
                },
            );
            let shut = d.range(0.65, 0.8);
            d.thump(shut, 1.0, 120.0, 0.12);
            d.struck(shut, 0.6, Material::Wood, 240.0, 0.18);
            d.transient(shut + 0.015, 0.3, 3000.0, 0.02);
            (room(0.4, 0.18), None)
        }
        Kind::Laser => {
            let start = d.range(900.0, 2200.0);
            let shape = Instrument {
                slide: d.range(-48.0, -26.0),
                vibrato_rate: d.range(30.0, 75.0),
                vibrato_depth: d.range(0.3, 2.5),
                fm_ratio: if variant == 2 { 2.01 } else { 0.0 },
                fm_depth: if variant == 2 { d.range(1.0, 3.0) } else { 0.0 },
                drive: 1.5,
                ..osc([Wave::Saw, Wave::Square, Wave::Sine][variant])
            };
            let length = d.range(0.15, 0.3);
            d.layer(
                0.0,
                0.9,
                &[(start, length)],
                [0.002, 0.08, 0.35, 0.1],
                shape,
            );
            d.transient(0.0, 0.35, 4000.0, 0.02);
            (room(0.25, 0.1), echo(d.range(0.07, 0.13), 0.28, 0.2))
        }
        Kind::Blaster => {
            d.transient(0.0, 0.9, 1800.0, 0.025);
            let low = d.range(110.0, 180.0);
            d.thump(0.0, 1.0, low, 0.18);
            let filter = d.filter(Low, 5000.0, 2.5, -3.5);
            let zap = d.range(500.0, 900.0);
            d.layer(
                0.0,
                0.6,
                &[(zap, 0.2)],
                [0.001, 0.2, 0.0, 0.06],
                Instrument {
                    slide: -30.0,
                    unison: 3,
                    detune: 30.0 + 20.0 * variant as f64,
                    filter,
                    drive: 2.5,
                    ..osc(Wave::Saw)
                },
            );
            d.noise(
                0.02,
                0.3,
                Wave::Noise,
                (Band, 2000.0, 1.0, -2.0),
                [0.005, 0.25, 0.0, 0.1],
                0.28,
            );
            (room(0.45, 0.16), None)
        }
        Kind::Sword => {
            d.noise(
                0.0,
                0.6,
                Wave::Noise,
                (Band, 1200.0, 2.5, 2.4),
                [0.07, 0.07, 0.0, 0.03],
                0.14,
            );
            let hit = d.range(0.11, 0.15);
            let ring = d.range(650.0, 1250.0);
            d.transient(hit, 0.7, 4500.0, 0.015);
            d.struck(hit, 0.9, Material::Metal, ring, [0.9, 0.5, 1.4][variant]);
            let scrape = d.range(1.45, 1.55);
            d.struck(hit + 0.004, 0.4, Material::Glass, ring * scrape, 0.5);
            (room(0.4, 0.17), None)
        }
        Kind::Hit => {
            let cutoff = d.range(2000.0, 4200.0);
            d.noise(
                0.0,
                0.8,
                Wave::Noise,
                (Low, cutoff, 0.8, -3.0),
                [0.001, 0.08, 0.0, 0.04],
                0.1,
            );
            let low = d.range(120.0, 210.0);
            d.thump(0.0, 1.0, low, 0.13);
            match variant {
                0 => d.drum(0.0, 0.4, Drum::Snare, 180.0, 0.09),
                1 => d.struck(0.0, 0.4, Material::Wood, low * 2.4, 0.1),
                _ => d.transient(0.0, 0.5, 3000.0, 0.018),
            }
            (room(0.25, 0.1), None)
        }
        Kind::Explosion => {
            d.transient(0.0, 0.8, 900.0, 0.04);
            let cutoff = d.range(1400.0, 2800.0);
            let body = d.range(0.45, 0.75);
            d.noise(
                0.0,
                1.0,
                Wave::Pink,
                (Low, cutoff, 0.9, -4.0),
                [0.006, 0.3, 0.4, 0.8],
                body,
            );
            let low = d.range(60.0, 100.0);
            d.thump(0.0, 1.0, low, body + 0.2);
            d.noise(
                0.05,
                0.7,
                Wave::Brown,
                (Low, 500.0, 0.7, -1.0),
                [0.05, 0.4, 0.5, 1.1],
                body + 0.3,
            );
            // Debris falling after the blast.
            for _ in 0..3 + 2 * variant {
                let at = d.range(0.2, 1.1);
                let cutoff = d.range(900.0, 3800.0);
                d.noise(
                    at,
                    0.22,
                    Wave::Noise,
                    (Band, cutoff, 2.0, -1.0),
                    [0.001, 0.05, 0.0, 0.02],
                    0.05,
                );
            }
            (room(0.7, 0.24), None)
        }
        Kind::Whoosh => {
            let cutoff = d.range(300.0, 800.0);
            let sweep = d.pick(&[3.0, 4.0, -3.0]);
            let q = d.range(1.8, 3.5);
            let half = d.range(0.16, 0.32);
            let wave = [Wave::Noise, Wave::Pink, Wave::Noise][variant];
            d.noise(
                0.0,
                1.0,
                wave,
                (Band, cutoff, q, sweep),
                [half, 0.05, 0.9, half],
                half,
            );
            d.noise(
                0.02,
                0.4,
                Wave::Pink,
                (Low, cutoff, 0.7, sweep * 0.5),
                [half, 0.05, 0.8, half],
                half,
            );
            (room(0.3, 0.14), None)
        }
        Kind::Drop => {
            // A water drop is a quickly rising sine, the Minnaert bubble.
            let count = 1 + variant;
            let mut at = 0.0;
            for i in 0..count {
                let hz = d.range(500.0, 1300.0);
                let r6 = d.range(10.0, 19.0);
                d.layer(
                    at,
                    1.0 / (1.0 + i as f64 * 0.4),
                    &[(hz, 0.06)],
                    [0.002, 0.06, 0.0, 0.03],
                    Instrument {
                        slide: r6,
                        ..osc(Wave::Sine)
                    },
                );
                at += d.range(0.09, 0.2);
            }
            (room(0.8, 0.3), None)
        }
        Kind::Bubble => {
            let mut at = 0.0;
            for _ in 0..6 + 3 * variant {
                let hz = d.range(180.0, 700.0);
                let gain = d.range(0.4, 1.0);
                let r7 = d.range(7.0, 16.0);
                d.layer(
                    at,
                    gain,
                    &[(hz, 0.045)],
                    [0.004, 0.045, 0.0, 0.02],
                    Instrument {
                        slide: r7,
                        ..osc(Wave::Sine)
                    },
                );
                at += d.range(0.03, 0.11);
            }
            (room(0.3, 0.14), None)
        }
        Kind::Engine => {
            let root = d.range(42.0, 75.0);
            let filter = d.filter(Low, 750.0, 1.2, 1.5);
            let rev = d.range(10.0, 20.0);
            let r8 = d.range(22.0, 36.0);
            let r9 = d.range(0.08, 0.22);
            let r10 = d.range(12.0, 30.0);
            d.layer(
                0.0,
                1.0,
                &[(root, 1.3)],
                [0.08, 0.2, 0.85, 0.35],
                Instrument {
                    slide: rev,
                    tremolo_rate: r8,
                    tremolo_depth: 0.45,
                    noise: r9,
                    unison: 3,
                    detune: r10,
                    sub: 0.4 + 0.2 * variant as f64,
                    filter,
                    drive: 2.4,
                    ..osc(Wave::Saw)
                },
            );
            (room(0.25, 0.1), None)
        }
        Kind::Thunder => {
            d.transient(0.0, 0.7, 1500.0, 0.06);
            d.noise(
                0.0,
                0.8,
                Wave::Pink,
                (Low, 3000.0, 0.7, -4.5),
                [0.004, 0.4, 0.2, 0.8],
                0.5,
            );
            let mut at = 0.1;
            for _ in 0..4 + variant {
                let cutoff = d.range(180.0, 500.0);
                let gain = d.range(0.5, 1.0);
                let length = d.range(0.3, 0.8);
                d.noise(
                    at,
                    gain,
                    Wave::Brown,
                    (Low, cutoff, 0.7, -0.8),
                    [0.06, 0.3, 0.5, 0.9],
                    length,
                );
                at += d.range(0.2, 0.55);
            }
            (room(0.9, 0.3), None)
        }
        _ => recipe(d, kind.spec()),
    }
}

pub fn generate(kind: Kind, mood: Mood, seed: &str) -> Score {
    let variation = seed_from(seed) ^ seed_from(kind.name());
    let mut rng = fastrand::Rng::with_seed(variation);
    let character = mood.character();
    let pitch = character.pitch * (0.9 + 0.22 * rng.f64());
    let time = character.length * (0.85 + 0.3 * rng.f64());
    let mut design = Design {
        rng,
        mood: character.clone(),
        tracks: Vec::new(),
        pitch,
        time,
    };
    let (mut reverb, echo) = match kind {
        Kind::Pistol
        | Kind::Rifle
        | Kind::Shotgun
        | Kind::Sniper
        | Kind::Machinegun
        | Kind::Cannon => gunshot(&mut design, kind),
        _ => {
            let effects = build(&mut design, kind);
            place_layers(&mut design, kind);
            accents(&mut design, kind);
            effects
        }
    };
    if character.space > 0.0 {
        let r = reverb.get_or_insert(Reverb {
            room: 0.5,
            mix: 0.0,
            damp: 0.5,
        });
        r.room = (r.room + character.space).min(1.0);
        r.mix = (r.mix + character.space * 0.6).min(0.6);
    }
    Score {
        name: kind.name().to_owned(),
        noise_seed: Some(variation as u32),
        bpm: 60.0,
        tracks: design.tracks,
        reverb,
        echo,
        ..Score::default()
    }
}
