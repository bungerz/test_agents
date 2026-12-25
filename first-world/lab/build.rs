//! A number that changes whenever the world's code or numbers change, so that no world is carried on with other rules by mistake.
use std::path::Path;

fn read(dir: &Path, x: &mut u64) {
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
    all.sort();
    for f in all {
        if f.is_dir() {
            read(&f, x);
        } else {
            for b in std::fs::read(&f).unwrap().into_iter().filter(|b| *b != b'\r') {
                *x = (*x ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
    }
}

fn main() {
    let mut x = 0xcbf29ce484222325;
    for d in ["../world/src", "../world/data"] {
        println!("cargo:rerun-if-changed={d}");
        read(Path::new(d), &mut x);
    }
    println!("cargo:rustc-env=WORLD_CODE={x:016x}");
}
