//! What one can see. A sign is one bit; a fact is about everything that bears its signs.
//! These are eyes, not opinions: which of them matters, and for what, people find out.

// what I do
pub const ALONG: u64 = 1; // go along with their word in what is done together
pub const JUDGE: u64 = 1 << 1; // go along with their word on whether somebody gets hit
pub const WORK: u64 = 1 << 2; // work with a thing they hold
pub const GIVE: u64 = 1 << 3;
pub const MUCH: u64 = 1 << 4;
pub const NOTHING: u64 = 1 << 5;
pub const TAKE: u64 = 1 << 6;
pub const HIT: u64 = 1 << 7;
pub const SHOW: u64 = 1 << 8;
pub const SWAP: u64 = 1 << 9;
pub const ASK: u64 = 1 << 10;
pub const DEEDS: u64 = (1 << 11) - 1;
// what was done before, and I answer it
pub const WORKED: u64 = 1 << 12;
pub const SHOWED: u64 = 1 << 13;
pub const ASKED: u64 = 1 << 14;
pub const TOOK: u64 = 1 << 15;
pub const REFUSED: u64 = 1 << 16;
pub const AGAINST: u64 = 1 << 17;
pub const HURT: u64 = 1 << 18; // they hit me
// what one sees of somebody
pub const STRONG: u64 = 1 << 24;
pub const OLDER: u64 = 1 << 25;
pub const NEW: u64 = 1 << 26; // young
pub const RIGHT: u64 = 1 << 27; // what they said turned out right more often than not
pub const BAND: u64 = 1 << 28; // wears the first band; the next two bits are the other bands. A band is good for nothing.
pub const BIG: u64 = 1 << 31; // holds the big thing one can work with
pub const RICH: u64 = 1 << 32;
pub const POOR: u64 = 1 << 33;
pub const TOP: u64 = 1 << 34; // more people listen to them than to anybody else here
pub const SOME: u64 = 1 << 35; // a few listen to them
pub const MASTER: u64 = 1 << 36; // does the hard craft well
pub const MINE: u64 = 1 << 37; // my mother or my child
pub const FAR: u64 = 1 << 38; // lives elsewhere
pub const SELF: u64 = 1 << 39; // it is my own word
pub const WRITTEN: u64 = 1 << 40; // it stands written, nobody says it now

/// The same signs on oneself: who I am here, this many bits further up.
pub const ME: u32 = 17;
pub const ROLE: u64 = STRONG | OLDER | NEW | RIGHT | 7 * BAND | BIG | RICH | POOR | TOP | SOME | MASTER;

pub const NAMES: [(u64, &str); 30] = [(ALONG, "go along"), (JUDGE, "hit whom they say"), (WORK, "work with their thing"), (GIVE, "give"), (MUCH, "much"), (NOTHING, "do nothing"), (TAKE, "take"), (HIT, "hit"), (SHOW, "show"), (SWAP, "swap"), (ASK, "ask"),
    (WORKED, "who worked for me"), (SHOWED, "who showed me"), (ASKED, "who asks"), (TOOK, "who took"), (REFUSED, "who refused"), (AGAINST, "who went against"), (HURT, "who hit me"),
    (STRONG, "strong"), (OLDER, "old"), (NEW, "young"), (RIGHT, "often right"), (BIG, "holds the big thing"), (RICH, "rich"), (POOR, "poor"), (TOP, "most listen to them"), (SOME, "some listen to them"), (MASTER, "master"), (MINE, "mine"), (SELF, "myself")];
pub fn tell(bits: u64) -> String {
    let mut v: Vec<String> = NAMES.iter().filter(|x| bits & x.0 != 0).map(|x| x.1.to_string()).collect();
    for b in 0..3 { if bits & BAND << b != 0 { v.push(format!("band {}", b + 1)); } }
    if bits & FAR != 0 { v.push("elsewhere".into()); }
    if bits & WRITTEN != 0 { v.push("written".into()); }
    let me = bits >> ME & ROLE;
    if bits >> 41 != 0 && me != 0 { v.push(format!("[when I am: {}]", tell(me))); }
    v.join(" + ")
}
