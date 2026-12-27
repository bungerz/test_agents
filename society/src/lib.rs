//! People who know nothing, together from the first day. What is given to them: given.rs. How they learn: head.rs. How they live: world.rs.
//! Nature: nature.rs. What is seen from outside: watch.rs. Design and marks: results/society/README.md.
pub mod given;
pub mod head;
pub mod luck;
pub mod nature;
pub mod watch;
pub mod world;

/// The user's prompt for the whole project is locked: whoever changes one letter of it makes this fail.
#[cfg(test)]
mod locked {
    #[test]
    fn the_prompt_is_unchanged() { let h = include_bytes!("../../docs/PROMPT.md").iter().fold(0xcbf29ce484222325u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100000001b3)); assert_eq!(h, 0x12a498f368fa05da, "docs/PROMPT.md was changed. Take it back from git"); }
}
