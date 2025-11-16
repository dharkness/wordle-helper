#![allow(
    clippy::collapsible_else_if,
    clippy::collapsible_if,
    clippy::too_many_arguments,
    dead_code
)]

mod mark;
mod state;

use std::io::{stdout, Write};

use mark::Mark;
use state::State;

fn main() {
    println!("Wordle helper");

    let words: Vec<String> = read_valid_words();
    let mut state = State::new();

    loop {
        let guess: Vec<char> = read_guess(&words);
        let marks: Vec<Mark> = read_marks(&guess);

        state.update(&guess, &marks);

        println!();
        if state.all_slots_confirmed() {
            println!("Congratulations!");
            break;
        }
        display_possible_words(&words, &state);

        println!();
        display_slot_and_letter_status(&state);
    }
}

fn read_valid_words() -> Vec<String> {
    std::fs::read_to_string("valid-wordle-words.txt")
        .expect("Failed to read file")
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

fn read_guess(words: &[String]) -> Vec<char> {
    loop {
        let guess = read_input("Guess");
        if guess.len() == 5 && guess.chars().all(|c| c.is_ascii_lowercase()) {
            if !words.contains(&guess) {
                println!("             not in list");
            }
            return guess.chars().collect();
        } else {
            println!("             must be 5 letters");
        }
    }
}

fn read_marks(guess: &[char]) -> Vec<Mark> {
    loop {
        let marks = read_input("Marks");
        if marks.len() == guess.len() {
            return marks.chars().filter_map(Mark::from_char).collect();
        } else {
            println!("             must be 5 of `=` correct place, `-` incorrect place, `.` not in word");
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

    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }

    let input = line.to_lowercase();

    exit_if_asked(input.trim());

    input
}

fn exit_if_asked(s: &str) {
    if ["e", "exit", "q", "quit"].contains(&s) {
        std::process::exit(0);
    }
}

fn display_possible_words(words: &[String], state: &State) {
    let mut iter = words.iter().filter(|w| state.matches(w)).peekable();

    if iter.peek().is_none() {
        println!("       No possible words remain!");
        return;
    }

    let mut i = 0usize;
    while let Some(word) = iter.next() {
        if i % 10 == 0 {
            print!("       ");
        }
        print!("{}", word);
        i += 1;
        if i % 10 == 0 {
            println!();
        } else if iter.peek().is_some() {
            print!(" ");
        }
    }
    if i % 10 != 0 {
        println!();
    }
}

fn display_slot_and_letter_status(state: &State) {
    state.needed_slot_rows()
        .iter()
        .for_each(|line| println!("       {}", line));
    println!("       {} {}", state.confirmed_letters(), state.available_letters());
}
