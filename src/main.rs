mod lecture_1;
mod lecture_2;
mod lecture_3;
mod lecture_4;

use std::{env, process};

fn main() {
    let lecture = env::args().nth(1);

    match lecture.as_deref() {
        Some("1") | Some("lecture_1") | Some("l1") => lecture_1::run(),
        Some("2") | Some("lecture_2") | Some("l2") => lecture_2::run(),
        Some("3") | Some("lecture_3") | Some("l3") => lecture_3::run(),
        Some("4") | Some("lecture_4") | Some("l4") => lecture_4::run(),
        _ => {
            eprintln!("Escolha uma lecture:");
            eprintln!("  cargo run 1");
            eprintln!("  cargo run 2");
            process::exit(1);
        }
    }
}
