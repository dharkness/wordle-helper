// rust
#![allow(
    clippy::collapsible_else_if,
    clippy::collapsible_if,
    clippy::too_many_arguments,
    dead_code
)]

use std::io::{stdout, Write};

fn main() {
    println!("Wordle helper\n");
    let words: Vec<String> = read_valid_words();

    loop {
        let guess = read_guess(&words);
        let marks = read_marks(&guess);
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
        print!("\nGuess: ");
        let _ = stdout().flush();
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let guess = input.trim().to_lowercase();

        exit_if_asked(&guess);
        if guess.len() == 5 {
            if !words.contains(&guess) {
                println!("             not in list");
            }
            return guess;
        } else {
            println!("             must be 5 letters");
        }
    }
}

fn read_marks(guess: &str) -> String {
    loop {
        print!("Marks: ");
        let _ = stdout().flush();
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let marks = input.trim().to_string();

        exit_if_asked(&marks);
        if marks.len() == 5 {
            return marks;
        } else {
            println!("       {guess}");
        }
    }
}

fn exit_if_asked(s: &str) {
    if ["e", "exit", "q", "quit"].contains(&s) {
        std::process::exit(0);
    }
}
