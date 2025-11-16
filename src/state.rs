use std::collections::HashSet;

use crate::mark::Mark;

#[derive(Debug, Default)]
pub struct Slot {
    /// Set once a letter is confirmed here
    confirmed: Option<char>,
    /// Letters that cannot be here
    eliminated: HashSet<char>,
}

#[derive(Debug, Default)]
pub struct Letter {
    /// Slot positions where this letter is confirmed
    confirmed: HashSet<usize>,
    /// Slot positions where this letter cannot be
    eliminated: HashSet<usize>,
    /// Minimum occurrences of this letter in the word
    at_least: usize,
}

#[derive(Debug, Default)]
pub struct State {
    slots: [Slot; 5],
    letters: [Letter; 26],
}

impl State {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| Slot::default()),
            letters: std::array::from_fn(|_| Letter::default()),
        }
    }

    #[inline]
    fn idx(c: char) -> usize {
        (c as u8 - b'a') as usize
    }

    pub fn slots(&self) -> &[Slot; 5] { &self.slots }

    pub fn letters(&self) -> &[Letter; 26] { &self.letters }

    pub fn all_slots_confirmed(&self) -> bool {
        self.slots.iter().all(|slot| slot.confirmed.is_some())
    }

    pub fn update(&mut self, guess: &[char], marks: &[Mark]) {
        assert_eq!(guess.len(), 5);
        assert_eq!(marks.len(), 5);

        // Count non-Wrong marks per letter for this guess (to update at_least).
        let mut present_in_guess = [0usize; 26];
        let mut seen_in_guess = [0usize; 26];

        // First pass: per-position evidence.
        for (i, (&ch, &mark)) in guess.iter().zip(marks.iter()).enumerate() {
            let li = &mut self.letters[Self::idx(ch)];
            seen_in_guess[Self::idx(ch)] += 1;

            match mark {
                Mark::Exact => {
                    // This slot is confirmed to be `ch`.
                    self.slots[i].confirmed = Some(ch);
                    self.slots[i].eliminated.remove(&ch);

                    li.confirmed.insert(i);
                    li.eliminated.remove(&i);

                    present_in_guess[Self::idx(ch)] += 1;
                }
                Mark::Close => {
                    // Letter exists elsewhere, not here.
                    self.slots[i].eliminated.insert(ch);
                    li.eliminated.insert(i);

                    present_in_guess[Self::idx(ch)] += 1;
                }
                Mark::Wrong => {
                    // Either truly absent or an overguess; definitely not in this slot.
                    self.slots[i].eliminated.insert(ch);
                    li.eliminated.insert(i);
                }
            }
        }

        // Second pass: per-letter constraints from this guess.
        for letter_idx in 0..26 {
            if seen_in_guess[letter_idx] == 0 {
                continue;
            }

            // Raise the lower bound on occurrences for this letter.
            let count_present = present_in_guess[letter_idx];
            let l = &mut self.letters[letter_idx];
            l.at_least = l.at_least.max(count_present);

            // If all sightings this turn were Wrong, eliminate the letter from all slots.
            if count_present == 0 {
                for pos in 0..5 {
                    l.eliminated.insert(pos);
                }
                let ch = (b'a' + letter_idx as u8) as char;
                for s in &mut self.slots {
                    s.eliminated.insert(ch);
                }
            }
        }
    }

    pub fn needed_slot_rows(&self) -> Vec<String> {
        let mut rows = Vec::new();
        for idx in 0..26 {
            let l = &self.letters[idx];
            if l.at_least <= l.confirmed.len() {
                continue;
            }
            
            let ch = (b'a' + idx as u8) as char;
            let mut row = String::with_capacity(5);
            let mut any = false;
            for pos in 0..5 {
                if let Some(_) = self.slots[pos].confirmed {
                    row.push(' ');
                } else if l.eliminated.contains(&pos) {
                    row.push(' ');
                } else {
                    row.push(ch);
                    any = true;
                }
            }
            if any {
                rows.push(row);
            }
        }
        rows
    }

    pub fn confirmed_letters(&self) -> String {
        let mut s = String::with_capacity(5);
        for i in 0..5 {
            s.push(self.slots[i].confirmed.unwrap_or('-'));
        }
        s
    }

    pub fn available_letters(&self) -> String {
        let mut s = String::with_capacity(26);
        for idx in 0..26 {
            let l = &self.letters[idx];
            if l.eliminated.len() < 5 {
                s.push((b'a' + idx as u8) as char);
            } else {
                s.push(' ');
            }
        }
        s
    }

    pub fn matches(&self, word: &str) -> bool {
        let chars: Vec<char> = word.chars().collect();
        if chars.len() != 5 {
            return false;
        }

        // Check confirmed slots
        for i in 0..5 {
            if let Some(ch) = self.slots[i].confirmed {
                if chars[i] != ch {
                    return false;
                }
            }
        }

        // Check eliminated letters and count occurrences per letter
        let mut letter_counts = [0usize; 26];
        for &ch in &chars {
            let idx = (ch as u8 - b'a') as usize;
            letter_counts[idx] += 1;

            // Letter must not be fully eliminated
            if self.letters[idx].eliminated.len() == 5 {
                return false;
            }
        }

        // Check at_least constraints
        for idx in 0..26 {
            let l = &self.letters[idx];
            if letter_counts[idx] < l.at_least {
                return false;
            }
        }

        // Check that letters don't appear in eliminated slots
        for i in 0..5 {
            let ch = chars[i];
            let idx = (ch as u8 - b'a') as usize;
            if self.letters[idx].eliminated.contains(&i) {
                return false;
            }
        }

        true
    }
}
