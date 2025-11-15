#![allow(
    clippy::collapsible_else_if,
    clippy::collapsible_if,
    clippy::too_many_arguments,
    dead_code
)]

mod mark;

use std::io::{stdout, Write};

use mark::Mark;

fn main() {
    println!("Wordle helper");
    let words: Vec<String> = read_valid_words();

    loop {
        println!();
        let guess = read_guess(&words);
        let marks = read_marks();
    }
}

fn read_valid_words() -> Vec<String> {
    std::fs::read_to_string("valid-wordle-words.txt")
        .expect("Failed to read file")
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

fn read_guess(words: &[String]) -> String {
    loop {
        let guess = read_input("Guess");
        if guess.len() == 5 && guess.chars().all(|c| c.is_ascii_lowercase()) {
            if !words.contains(&guess) {
                println!("             not in list");
            }
            return guess;
        } else {
            println!("             must be 5 letters");
        }
    }
}

fn read_marks() -> Vec<Mark> {
    loop {
        let marks = read_input("Marks");
        if marks.len() == 5 {
            return marks
                .chars()
                .filter_map(Mark::from_char)
                .collect();
        } else {
            println!("             '=' correct place, '-' incorrect place, 'x' not in word");
        }
    }
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}: ");
    let _ = stdout().flush();
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .expect("Failed to read line");
    let input = line.trim().to_lowercase();
    exit_if_asked(&input);
    input
}

fn exit_if_asked(s: &str) {
    if ["e", "exit", "q", "quit"].contains(&s) {
        std::process::exit(0);
    }
}
