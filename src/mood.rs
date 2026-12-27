//! Feelings and what they mean musically and sonically. Tempo and energy follow
//! arousal; mode and brightness follow valence.

use crate::spec;
use crate::theory::Mode;

library! {
    /// How a sound should feel.
    Mood {
        Neutral "neutral" "plain" ""
            "",
        Happy "happy" "bright" "joy joyful glad"
            "t=1.1 b=1.3 d=.7 p=1.15 len=.9 modes=maj,lyd,mix",
        Joyful "joyful" "bright" "elated jubilant"
            "t=1.18 b=1.4 d=.8 v=1.05 p=1.2 len=.85 modes=maj,lyd",
        Cheerful "cheerful" "bright" "sunny upbeat"
            "t=1.12 b=1.25 d=.7 p=1.2 len=.8 modes=maj,mix",
        Playful "playful" "bright" "fun silly quirky cute"
            "t=1.15 b=1.2 d=.75 p=1.3 len=.7 modes=lyd,maj,mix",
        Hopeful "hopeful" "bright" "optimistic"
            "t=1.0 b=1.1 d=.6 sp=.12 modes=maj,lyd",
        Triumphant "triumphant" "bright" "victory victorious winning"
            "t=1.05 b=1.3 d=.85 v=1.1 sp=.15 p=1.05 len=1.3 dr=1.2 modes=maj,mix,lyd",
        Euphoric "euphoric" "bright" "ecstatic bliss"
            "t=1.18 b=1.45 d=.9 v=1.1 sp=.2 p=1.1 dr=1.2 reg=1 modes=maj,lyd",
        Uplifting "uplifting" "bright" "inspiring motivational"
            "t=1.08 b=1.25 d=.75 sp=.15 modes=maj,lyd",
        Energetic "energetic" "intense" "excited hype fast"
            "t=1.25 b=1.4 d=.95 v=1.05 p=1.1 len=.75 dr=1.3 modes=mix,maj,dor",
        Aggressive "aggressive" "intense" "violent brutal savage"
            "t=1.22 b=1.25 d=.95 v=1.2 p=.8 len=.8 dr=3 reg=-1 modes=phr,min,phrdom",
        Angry "angry" "intense" "rage furious mad"
            "t=1.2 b=1.1 d=.9 v=1.2 p=.75 len=.9 dr=3.5 reg=-1 modes=phr,loc,min",
        Furious "furious" "intense" "berserk frenzy"
            "t=1.35 b=1.3 d=1 v=1.2 p=.85 len=.7 dr=4 reg=-1 modes=phr,phrdom,loc",
        Fierce "fierce" "intense" "combat fight battle warrior"
            "t=1.18 b=1.2 d=.95 v=1.18 p=.85 dr=2.2 modes=phrdom,phr,hung",
        Chaotic "chaotic" "intense" "wild crazy frantic"
            "t=1.3 b=1.4 d=1 v=1.1 p=1.05 len=.6 dr=2.5 modes=loc,dbl,hung",
        Urgent "urgent" "intense" "hurry emergency chase"
            "t=1.3 b=1.15 d=.9 v=1.1 len=.7 dr=1.4 modes=min,phr,harm",
        Heroic "heroic" "grand" "hero brave courage"
            "t=1.04 b=1.15 d=.8 v=1.1 sp=.18 p=.9 len=1.3 dr=1.2 modes=maj,mix,dor",
        Epic "epic" "grand" "huge massive cinematic"
            "d=.85 v=1.1 sp=.2 p=.75 len=1.5 dr=1.3 modes=min,dor,mix",
        Majestic "majestic" "grand" "royal regal noble"
            "t=.9 b=1.1 d=.6 v=1.05 sp=.28 p=.85 len=1.6 modes=maj,lyd,mix",
        Powerful "powerful" "grand" "strong mighty"
            "t=1.02 d=.8 v=1.2 sp=.1 p=.7 len=1.3 dr=2 modes=min,mix",
        Calm "calm" "gentle" "relax relaxed chill still"
            "t=.8 b=.7 d=.3 v=.75 sp=.12 p=.95 len=1.2 dr=.8 modes=maj,lyd",
        Peaceful "peaceful" "gentle" "serene tranquil"
            "t=.75 b=.75 d=.25 v=.7 sp=.2 len=1.4 dr=.8 modes=maj,lyd",
        Cozy "cozy" "gentle" "comfy homely warm"
            "t=.85 b=.65 d=.45 v=.75 p=.9 modes=maj,dor,mix",
        Tender "tender" "gentle" "soft gentle delicate"
            "t=.78 b=.8 d=.35 v=.65 sp=.12 len=1.2 modes=maj,min",
        Dreamy "dreamy" "gentle" "dream float floating"
            "t=.82 b=.85 d=.4 v=.8 sp=.3 len=1.4 reg=1 modes=lyd,maj",
        Magical "magical" "gentle" "enchanted fairy wonder"
            "t=.92 b=1.3 d=.55 v=.85 sp=.3 p=1.25 len=1.4 reg=1 modes=lyd,lyddom,maj",
        Ethereal "ethereal" "gentle" "heavenly angelic airy"
            "t=.7 b=1.1 d=.25 v=.7 sp=.45 p=1.1 len=1.8 reg=1 modes=lyd,maj",
        Romantic "romantic" "gentle" "love lovely"
            "t=.85 b=.85 d=.45 v=.85 sp=.15 len=1.2 modes=maj,min",
        Nostalgic "nostalgic" "wistful" "nostalgia memory memories"
            "t=.9 b=.65 d=.5 v=.85 sp=.12 modes=dor,mix,maj",
        Bittersweet "bittersweet" "wistful" "farewell goodbye"
            "t=.82 b=.8 d=.45 v=.8 sp=.2 len=1.2 modes=mix,dor,min",
        Sad "sad" "wistful" "sorrow unhappy cry"
            "t=.72 b=.6 d=.3 v=.75 sp=.18 p=.8 len=1.35 modes=min,dor",
        Melancholy "melancholy" "wistful" "melancholic gloomy blue"
            "t=.75 b=.55 d=.35 v=.7 sp=.22 p=.82 len=1.4 modes=min,harm,dor",
        Lonely "lonely" "wistful" "alone empty isolated"
            "t=.66 b=.6 d=.18 v=.65 sp=.38 p=.85 len=1.6 modes=min,dor",
        Tragic "tragic" "wistful" "grief mourning loss funeral"
            "t=.65 b=.55 d=.35 v=.9 sp=.3 p=.7 len=1.7 modes=harm,min,phr",
        Mysterious "mysterious" "shadow" "mystery curious secret"
            "t=.82 b=.7 d=.35 v=.8 sp=.25 p=.9 len=1.3 modes=dor,phr,harm",
        Sneaky "sneaky" "shadow" "stealth creeping spy"
            "t=.92 b=.65 d=.4 v=.6 p=.9 len=.6 modes=harm,hung,dor",
        Eerie "eerie" "shadow" "creepy uncanny haunted"
            "t=.68 b=.6 d=.2 v=.7 sp=.4 p=.9 len=1.7 modes=loc,dbl,hung",
        Tense "tense" "shadow" "suspense anxious danger"
            "t=1.12 b=.9 d=.8 p=.92 dr=1.2 reg=-1 modes=phr,harm",
        Dark "dark" "shadow" "grim sinister"
            "t=.85 b=.45 d=.5 sp=.2 p=.65 len=1.35 dr=1.5 reg=-1 modes=phr,min,harm",
        Ominous "ominous" "shadow" "doom foreboding looming"
            "t=.68 b=.4 d=.3 v=.95 sp=.32 p=.55 len=1.8 dr=1.8 reg=-1 modes=phr,loc,harm",
        Horror "horror" "shadow" "scary terror fear nightmare"
            "t=.75 b=.55 d=.35 sp=.35 p=.6 len=1.6 dr=2 reg=-1 modes=loc,dbl,phr",
        Evil "evil" "shadow" "demonic villain wicked"
            "t=.95 b=.5 d=.7 v=1.1 sp=.2 p=.55 len=1.3 dr=2.8 reg=-1 modes=phrdom,loc,dbl",
        Cold "cold" "texture" "ice frozen winter"
            "t=.8 b=1.35 d=.3 v=.7 sp=.35 p=1.15 len=1.4 reg=1 modes=min,dor,mel",
        Futuristic "futuristic" "texture" "scifi sci-fi cyber"
            "t=1.05 b=1.35 d=.7 sp=.15 dr=1.4 modes=dor,lyddom,mel",
        Ancient "ancient" "texture" "old primal ritual"
            "t=.85 b=.65 d=.45 sp=.25 p=.75 len=1.3 modes=dor,phrdom,dbl",
        Exotic "exotic" "texture" "desert foreign"
            "t=.98 d=.6 sp=.15 modes=phrdom,dbl,hung,ukr",
        Hypnotic "hypnotic" "texture" "trance repetitive"
            "b=.85 d=.6 v=.9 sp=.22 len=1.1 modes=dor,phr",
        Gritty "gritty" "texture" "dirty grimy raw"
            "t=.95 b=.7 d=.65 v=1.1 p=.8 dr=3.5 modes=min,dor",
    }
}

/// Multipliers are relative to the neutral version of a style.
#[derive(Debug, Clone)]
pub struct Character {
    pub tempo: f64,
    /// Filter cutoffs.
    pub brightness: f64,
    /// Note and drum density, 0 to 1.
    pub density: f64,
    pub velocity: f64,
    /// Added reverb.
    pub space: f64,
    /// Pitch of sound effects.
    pub pitch: f64,
    /// Length of sound effects.
    pub length: f64,
    pub drive: f64,
    /// Octaves the melody moves.
    pub register: i32,
    /// Empty means the style picks.
    pub modes: Vec<Mode>,
}

impl Mood {
    pub fn character(self) -> Character {
        let text = self.spec();
        let value = |key: &str, default: f64| {
            spec::get(text, key).map_or(default, |v| spec::number(v, || 0.5))
        };
        Character {
            tempo: value("t", 1.0),
            brightness: value("b", 1.0),
            density: value("d", 0.6),
            velocity: value("v", 1.0),
            space: value("sp", 0.0),
            pitch: value("p", 1.0),
            length: value("len", 1.0),
            drive: value("dr", 1.0),
            register: value("reg", 0.0) as i32,
            modes: spec::get(text, "modes").map_or_else(Vec::new, Mode::list),
        }
    }
}
