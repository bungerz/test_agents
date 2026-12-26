// Every record carries the version of the program that made it.
fn main() {
    let run = |a: &[&str]| std::process::Command::new("git").args(a).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let changed = !run(&["status", "--porcelain", "--", "../nature", "../people"]).is_empty();
    println!("cargo:rustc-env=WORLD_VERSION={}{}", run(&["log", "-1", "--format=%h", "--", "../nature", "../people"]), if changed { "-changed" } else { "" });
    // All of it, the tables in `nature/data` too: they are built in, so another table is another version.
    println!("cargo:rerun-if-changed=../nature");
    println!("cargo:rerun-if-changed=../people");
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/index");
}
