// Written by Copilot from the Rust version with human prompts to fix a few bugs.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <stdbool.h>

#define WORD_LEN 5
#define ALPH 26

typedef struct {
    char confirmed[WORD_LEN];           // 0 if unknown, otherwise letter
    bool slot_disallowed[WORD_LEN][ALPH];
    bool eliminated[ALPH];
    int at_least[ALPH];
} State;

void state_init(State *s) {
    memset(s, 0, sizeof(*s));
}

static int letter_index(char c) { return c - 'a'; }

void state_update(State *s, const char *guess, const char *marks) {
    int present_count[ALPH] = {0};
    // First pass: count '=' or '-' for each letter
    for (int i = 0; i < WORD_LEN; ++i) {
        char m = marks[i];
        if (m == '=' || m == '-') {
            present_count[letter_index(guess[i])]++;
        }
    }
    // Apply '=' (confirmations)
    for (int i = 0; i < WORD_LEN; ++i) {
        if (marks[i] == '=') {
            s->confirmed[i] = guess[i];
        }
    }
    // Apply other marks
    for (int i = 0; i < WORD_LEN; ++i) {
        char g = guess[i];
        int li = letter_index(g);
        char m = marks[i];
        if (m == '-') {
            s->slot_disallowed[i][li] = true;
            if (s->at_least[li] < present_count[li]) s->at_least[li] = present_count[li];
        } else if (m == '.') {
            if (present_count[li] == 0) {
                s->eliminated[li] = true;
            } else {
                // This position cannot be the letter (extra occurrence)
                s->slot_disallowed[i][li] = true;
            }
        }
    }
    // Ensure at_least accounts for confirmed slots as well
    for (int a = 0; a < ALPH; ++a) {
        if (s->at_least[a] < present_count[a]) s->at_least[a] = present_count[a];
    }
}

bool all_slots_confirmed(const State *s) {
    for (int i = 0; i < WORD_LEN; ++i) if (s->confirmed[i] == 0) return false;
    return true;
}

bool word_contains_char(const char *w, char c) {
    for (int i = 0; i < WORD_LEN; ++i) if (w[i] == c) return true;
    return false;
}

bool state_matches(const State *s, const char *w) {
    // confirmed slots
    for (int i = 0; i < WORD_LEN; ++i) {
        if (s->confirmed[i] && w[i] != s->confirmed[i]) return false;
    }
    // per-slot disallowed
    for (int i = 0; i < WORD_LEN; ++i) {
        int li = letter_index(w[i]);
        if (s->slot_disallowed[i][li]) return false;
    }
    // eliminated letters
    for (int a = 0; a < ALPH; ++a) {
        if (s->eliminated[a]) {
            char c = 'a' + a;
            if (word_contains_char(w, c)) return false;
        }
    }
    // letter counts and required placement in unconfirmed slots
    int confirmed_count[ALPH] = {0};
    for (int i = 0; i < WORD_LEN; ++i) {
        if (s->confirmed[i]) confirmed_count[letter_index(s->confirmed[i])]++;
    }
    int word_total[ALPH] = {0};
    for (int i = 0; i < WORD_LEN; ++i) word_total[letter_index(w[i])]++;
    for (int a = 0; a < ALPH; ++a) {
        if (s->at_least[a] > 0) {
            if (word_total[a] < s->at_least[a]) return false;
            int need_extra = s->at_least[a] - confirmed_count[a];
            if (need_extra > 0) {
                // Count occurrences of this letter in unconfirmed slots of the candidate
                int unconfirmed_places = 0;
                for (int i = 0; i < WORD_LEN; ++i) {
                    if (s->confirmed[i] == 0 && w[i] == (char)('a' + a)) unconfirmed_places++;
                }
                if (unconfirmed_places < need_extra) return false;
            }
        }
    }
    return true;
}

// Read whole file into dynamic array of strings
char **read_valid_words(const char *path, size_t *out_count) {
    FILE *f = fopen(path, "r");
    if (!f) {
        fprintf(stderr, "Failed to open %s\n", path);
        exit(1);
    }
    char line[128];
    size_t cap = 1024;
    size_t n = 0;
    char **arr = malloc(cap * sizeof(char*));
    while (fgets(line, sizeof(line), f)) {
        // trim newline and spaces
        char *s = line;
        while (*s && isspace((unsigned char)*s)) s++;
        if (*s == 0) continue;
        char *e = s + strlen(s) - 1;
        while (e > s && isspace((unsigned char)*e)) { *e = 0; e--; }
        if ((int)strlen(s) != WORD_LEN) continue;
        for (int i = 0; i < WORD_LEN; ++i) s[i] = tolower((unsigned char)s[i]);
        if (n >= cap) { cap *= 2; arr = realloc(arr, cap * sizeof(char*)); }
        arr[n++] = strdup(s);
    }
    fclose(f);
    *out_count = n;
    return arr;
}

bool contains_word(char **words, size_t count, const char *w) {
    for (size_t i = 0; i < count; ++i) if (strcmp(words[i], w) == 0) return true;
    return false;
}

void read_input_prompt(const char *prompt, char *out, size_t outcap) {
    printf("%s: ", prompt);
    fflush(stdout);
    if (!fgets(out, outcap, stdin)) { puts(""); exit(0); }
    // strip only the trailing newline (keep other spaces)
    size_t L = strlen(out);
    if (L > 0 && out[L-1] == '\n') { out[--L] = 0; }
    // to lowercase
    for (size_t i = 0; i < L; ++i) out[i] = tolower((unsigned char)out[i]);
    if (strcmp(out, "e") == 0 || strcmp(out, "exit") == 0 || strcmp(out, "q") == 0 || strcmp(out, "quit") == 0) exit(0);
}

void display_possible_words(char **words, size_t count, const State *s) {
    size_t matches = 0;
    for (size_t i = 0; i < count; ++i) if (state_matches(s, words[i])) matches++;
    if (matches == 0) {
        printf("       No possible words remain!\n");
        return;
    }
    size_t printed = 0;
    for (size_t i = 0; i < count; ++i) {
        if (!state_matches(s, words[i])) continue;
        if (printed % 10 == 0) printf("       ");
        printf("%s", words[i]);
        printed++;
        if (printed % 10 == 0) printf("\n");
        else {
            // check if more to come
            // find next match after i
            bool more = false;
            for (size_t j = i + 1; j < count; ++j) if (state_matches(s, words[j])) { more = true; break; }
            if (more) printf(" ");
        }
    }
    if (printed % 10 != 0) printf("\n");
}

void display_slot_and_letter_status(const State *s) {
    // For letters that need placement (at_least > confirmed in state),
    // print one row of exactly WORD_LEN characters: letter if allowed, space if not.
    for (int a = 0; a < ALPH; ++a) {
        int confirmed_count = 0;
        for (int i = 0; i < WORD_LEN; ++i) if (s->confirmed[i] == (char)('a' + a)) confirmed_count++;
        if (s->eliminated[a]) continue;
        if (s->at_least[a] > confirmed_count) {
            printf("       ");
            for (int i = 0; i < WORD_LEN; ++i) {
                if (s->confirmed[i] == 0 && !s->slot_disallowed[i][a]) putchar('a' + a);
                else putchar(' ');
            }
            printf("\n");
        }
    }

    // confirmed letters string
    char conf[WORD_LEN + 1];
    for (int i = 0; i < WORD_LEN; ++i) conf[i] = s->confirmed[i] ? s->confirmed[i] : '-';
    conf[WORD_LEN] = 0;

    // available letters: show each alphabet letter or a space if eliminated,
    // with exactly one space between each column.
    char avail[ALPH * 2 + 1];
    int p = 0;
    for (int a = 0; a < ALPH; ++a) {
        char ch = s->eliminated[a] ? ' ' : (char)('a' + a);
        avail[p++] = ch;
        if (a != ALPH - 1) avail[p++] = ' ';
    }
    avail[p] = '\0';

    printf("       %s %s\n", conf, avail);
}

int main(void) {
    puts("Wordle helper");
    size_t wc = 0;
    char **words = read_valid_words("valid-wordle-words.txt", &wc);
    State state;
    state_init(&state);

    char guess_in[128];
    char marks_in[128];

    while (1) {
        // read guess
        while (1) {
            read_input_prompt("Guess", guess_in, sizeof(guess_in));
            if ((int)strlen(guess_in) == WORD_LEN && strspn(guess_in, "abcdefghijklmnopqrstuvwxyz") == WORD_LEN) {
                if (!contains_word(words, wc, guess_in)) {
                    printf("             not in list\n");
                }
                break;
            } else {
                printf("             must be 5 letters\n");
            }
        }
        // read marks
        while (1) {
            read_input_prompt("Marks", marks_in, sizeof(marks_in));
            if ((int)strlen(marks_in) == WORD_LEN) {
                bool ok = true;
                for (int i = 0; i < WORD_LEN; ++i) {
                    char ch = marks_in[i];
                    if (ch == ' ') ch = '.';
                    if (!(ch == '=' || ch == '-' || ch == '.')) { ok = false; break; }
                }
                if (!ok) {
                    printf("             must be 5 of `=` correct place, `-` incorrect place, `.` not in word\n");
                    continue;
                }
                // normalize spaces to '.' so rest of the code sees '.' consistently
                for (int i = 0; i < WORD_LEN; ++i) if (marks_in[i] == ' ') marks_in[i] = '.';
                break;
            } else {
                printf("             must be 5 of `=` correct place, `-` incorrect place, `.` not in word\n");
            }
        }

        state_update(&state, guess_in, marks_in);
        printf("\n");
        if (all_slots_confirmed(&state)) {
            printf("Congratulations!\n");
            break;
        }
        display_possible_words(words, wc, &state);
        printf("\n");
        display_slot_and_letter_status(&state);
    }

    // cleanup
    for (size_t i = 0; i < wc; ++i) free(words[i]);
    free(words);
    return 0;
}
