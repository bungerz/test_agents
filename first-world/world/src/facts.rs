//! Regular facts of nature that a head can grasp. Nature always obeys all of them.
//! A person can only use, in planning something new, the ones he or she has noticed or been taught.
//! None of them is about how people should live together.

pub type Fact = u8;
pub type Facts = u64;

macro_rules! facts {
    ($($n:ident = $text:expr),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u8)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum F { $($n),* }
        pub const FACT_TEXT: &[&str] = &[$($text),*];
        pub const FACT_NAMES: &[&str] = &[$(stringify!($n)),*];
    };
}

facts! {
    Sharp = "a sharper edge cuts faster",
    HardSoft = "a harder thing marks a softer one",
    Heavy = "a heavier thing hits harder",
    LongSwing = "a handle makes a blow harder and reaches further",
    Tough = "tough things last, brittle things chip",
    GlassyBreaks = "smooth even stone breaks into sharp pieces",
    RoughRubs = "rough stone wears other things down",
    Springs = "a bent rod jumps back and throws",
    Twisting = "twisted fibres hold much more than loose ones",
    Crossing = "crossed strands make one sheet",
    Hollow = "hollow things hold other things",
    Tight = "tight things keep water in or out",
    Rolling = "round things roll and drag less",
    Turning = "a thing that turns on a pin keeps going",
    Floating = "light and hollow things float and carry",
    WideCatches = "wide things catch wind and running water",
    FurWarms = "soft thick stuff keeps the warmth in",
    CoverDry = "a cover keeps off rain and wind",
    WideDigs = "a wide strong blade moves more earth",
    RubFire = "rubbing dry wood makes fire",
    FireCooks = "fire makes food softer and safer",
    FireHardens = "fire turns wet earth into stone",
    ClosedHotter = "a closed fire is hotter",
    AirHotter = "more air makes a fire hotter",
    SmotherChar = "wood burnt without air leaves black fuel",
    StoneChanges = "some stones change in a very hot fire",
    Pouring = "what melts takes the form it is poured in",
    MixHarder = "metals melted together can be harder than each alone",
    HammerHard = "hammering makes metal harder",
    Quench = "hot dark metal dipped in water gets very hard",
    SandMelts = "sand with ash or salt crust melts into clear stone",
    LimeSets = "burnt white stone mixed with water becomes stone again",
    SeedsGrow = "seeds grow where they fall",
    WaterGrows = "plants grow better with enough water",
    BareGrows = "plants grow better in loosened, cleared ground",
    FeedSoil = "dung and ash make ground stronger again",
    LikeParents = "young are like their parents",
    FedStay = "animals that are fed stay near",
    DryKeeps = "dry food keeps",
    SaltSmoke = "salt and smoke keep meat",
    MiceGnaw = "mice get into open stores, not into closed ones",
    Souring = "wet food left to stand turns sour or strong",
    Soaking = "soaking frees fibres and takes bitterness away",
    BarkKeepsHide = "bark water keeps hide from rotting",
    BeastsPull = "beasts can pull and carry",
    WaterPushes = "running water pushes",
    WindPushes = "wind pushes",
    SteamPushes = "water boiled in a closed place pushes hard",
    SeasonsReturn = "the seasons come back in the same order",
    Practice = "doing a thing often makes it quicker",
    CrowdSick = "sickness jumps between people who live close",
    PressMoulds = "a thing pressed into soft earth leaves its form",
    ThornsStop = "animals eat what grows, and thorns keep them out",
    SignSounds = "a mark can stand for how a word sounds",
    FoulWater = "dirt in the water makes the belly ill",
    CloseFit = "what fits closely in a pipe pushes and sucks what is in it",
}

pub const FACT_COUNT: usize = FACT_TEXT.len();
pub const ALL_FACTS: Facts = !0;

#[inline]
pub fn has(know: Facts, l: F) -> bool {
    know >> (l as u8) & 1 == 1
}
#[inline]
pub fn bit(l: F) -> Facts {
    1u64 << (l as u8)
}
