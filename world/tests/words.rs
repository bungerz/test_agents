//! The world must know nothing of what we hope to see: none of these words may stand anywhere in it.

const NEVER: &[&str] = &[
    "farm", "farmer", "farming", "farms", "property", "owner", "owners", "owned", "owns", "ownership", "trade", "trader", "trading", "market", "money", "coin", "price", "prices", "city", "cities", "town", "army", "armies",
    "soldier", "tribute", "tax", "taxes", "law", "laws", "court", "judge", "country", "company", "companies", "science", "scientist", "leader", "leaders", "chief", "king", "queen", "lord", "rank", "ranks", "caste",
    "job", "jobs", "wage", "wages", "salary", "marriage", "marry", "husband", "wife", "writing", "religion", "god", "gods", "priest", "calendar", "inherit", "inheritance", "heir", "slave", "slaves", "police", "government", "bank", "contract",
    "loan", "interest", "profit", "school", "temple",
];

#[test]
fn the_world_does_not_know_our_words() {
    let mut bad = vec![];
    for dir in ["src", "data"] {
        let Ok(files) = std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)) else { continue };
        for f in files.flatten() {
            let Ok(text) = std::fs::read_to_string(f.path()) else { continue };
            for (n, line) in text.lines().enumerate() {
                for w in line.to_lowercase().split(|c: char| !c.is_alphabetic()) {
                    if NEVER.contains(&w) {
                        bad.push(format!("{}:{}: {w}", f.file_name().to_string_lossy(), n + 1));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_world_cannot_reach_those_who_watch_it() {
    let toml = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    for w in ["trials", "watch", "lab"] {
        assert!(!toml.contains(w), "the world package uses {w}");
    }
}
