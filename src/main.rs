/*
 * How to compile and run this Rust program:
 *
 * ... (Steps 1-5 are the same) ...
 *
 * 6. Build the project:
 * In your terminal, from the project directory, run:
 * > cargo build --release
 *
 * 7. Run the compiled executable with the file path as an argument:
 * After building, the executable is at `target/release/automatic_typer_rust`.
 * Run it from your project directory like this:
 *
 * > ./target/release/automatic_typer_rust input.txt --delay 7 --speed 60 --typo-rate 0.02
 *
 * You can change the delay, speed, and typo-rate, or omit them to use the defaults.
 * A --typo-rate of 0.0 means no typos, and 0.02 means a 2% chance per character.
 */

// Import necessary crates and modules
use clap::Parser;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use rand::Rng;
// --- ADDED: Imports for new pausing logic ---
use rand::seq::IteratorRandom;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::thread;
use std::time::Duration;

/// A program that types out the content of a given text file with a realistic pace and typos.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The path to the .txt file containing the text to type
    file_path: String,

    /// The delay in seconds before typing starts
    #[arg(short, long, default_value_t = 5)]
    delay: u64,

    /// The base typing speed in milliseconds between keystrokes
    #[arg(short, long, default_value_t = 80)]
    speed: u64,

    /// The probability of a typo for each character (0.0 to 1.0)
    #[arg(long, default_value_t = 0.02)]
    typo_rate: f64,
}

/// Creates a map of characters to their neighbors on a QWERTY keyboard.
fn get_qwerty_neighbors() -> HashMap<char, Vec<char>> {
    let mut map = HashMap::new();
    map.insert('a', vec!['q', 'w', 's', 'z']);
    map.insert('b', vec!['v', 'g', 'h', 'n']);
    map.insert('c', vec!['x', 'd', 'f', 'v']);
    map.insert('d', vec!['s', 'e', 'r', 'f', 'c', 'x']);
    map.insert('e', vec!['w', 's', 'd', 'r']);
    map.insert('f', vec!['d', 'r', 't', 'g', 'v', 'c']);
    map.insert('g', vec!['f', 't', 'y', 'h', 'b', 'v']);
    map.insert('h', vec!['g', 'y', 'u', 'j', 'n', 'b']);
    map.insert('i', vec!['u', 'j', 'k', 'o']);
    map.insert('j', vec!['h', 'u', 'i', 'k', 'n', 'm']);
    map.insert('k', vec!['j', 'i', 'o', 'l', 'm']);
    map.insert('l', vec!['k', 'o', 'p']);
    map.insert('m', vec!['n', 'j', 'k', 'l']);
    map.insert('n', vec!['b', 'h', 'j', 'm']);
    map.insert('o', vec!['i', 'k', 'l', 'p']);
    map.insert('p', vec!['o', 'l']);
    map.insert('q', vec!['w', 'a', 's']);
    map.insert('r', vec!['e', 'd', 'f', 't']);
    map.insert('s', vec!['a', 'w', 'e', 'd', 'z', 'x']);
    map.insert('t', vec!['r', 'f', 'g', 'y']);
    map.insert('u', vec!['y', 'h', 'j', 'i']);
    map.insert('v', vec!['c', 'f', 'g', 'b']);
    map.insert('w', vec!['q', 'a', 's', 'e']);
    map.insert('x', vec!['z', 's', 'd', 'c']);
    map.insert('y', vec!['t', 'g', 'h', 'u']);
    map.insert('z', vec!['a', 's', 'x']);
    map.insert(' ', vec!['c', 'v', 'b', 'n', 'm']);
    map
}

fn type_like_a_human(
    text_to_type: &str,
    initial_delay_secs: u64,
    base_typing_speed_ms: u64,
    typo_rate: f64,
) {
    println!("Typing will start in {} seconds.", initial_delay_secs);
    println!("Please switch to the window where you want the text to be typed.");
    thread::sleep(Duration::from_secs(initial_delay_secs));
    println!("Starting to type...");

    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut rng = rand::thread_rng();
    let qwerty_neighbors = get_qwerty_neighbors();

    // --- NEW: Paragraph-based typing logic ---
    let paragraphs: Vec<&str> = text_to_type.split("\n\n").collect();
    let num_paragraphs = paragraphs.len();

    for (i, paragraph) in paragraphs.iter().enumerate() {
        // --- NEW: Thinking Breaks Setup ---
        // 1. Find all possible break points (after commas or end-of-sentence).
        let possible_break_indices: Vec<usize> = paragraph
            .char_indices()
            .filter(|&(_, c)| c == ',' || c == '.' || c == '!' || c == '?')
            .map(|(i, _)| i)
            .collect();

        // 2. Decide how many breaks to take and randomly select their indices.
        let mut thinking_break_indices = HashSet::new();
        if !possible_break_indices.is_empty() {
            let max_breaks = std::cmp::min(6, possible_break_indices.len());
            let num_breaks_to_take = if max_breaks > 0 { rng.gen_range(1..=max_breaks) } else { 0 };

            thinking_break_indices = possible_break_indices
                .iter()
                .choose_multiple(&mut rng, num_breaks_to_take)
                .into_iter()
                .cloned()
                .collect();
        }

        // --- Typing loop for the current paragraph ---
        for (char_index, char_to_type) in paragraph.char_indices() {
            // Typo simulation logic
            let is_typable_char = char_to_type.is_alphabetic() || char_to_type == ' ';
            if is_typable_char && rng.r#gen::<f64>() < typo_rate {
                if let Some(neighbors) = qwerty_neighbors.get(&char_to_type.to_ascii_lowercase()) {
                    let typo_char = neighbors[rng.gen_range(0..neighbors.len())];
                    enigo.text(&typo_char.to_string()).unwrap();
                    thread::sleep(Duration::from_millis(rng.gen_range(100..200)));
                    enigo.key(Key::Backspace, Direction::Click).unwrap();
                    thread::sleep(Duration::from_millis(rng.gen_range(50..100)));
                }
            }

            // Type the correct character
            enigo.text(&char_to_type.to_string()).unwrap();

            // Natural pacing logic
            let random_offset_ms: i64 = rng.gen_range(-20..=20);
            let mut final_delay_ms = (base_typing_speed_ms as i64 + random_offset_ms).max(0) as u64;
            match char_to_type {
                ' ' => final_delay_ms += rng.gen_range(30..80),
                '.' | '!' | '?' => final_delay_ms += rng.gen_range(150..300),
                _ => {}
            }
            thread::sleep(Duration::from_millis(final_delay_ms));

            // --- NEW: Check for scheduled thinking break ---
            if thinking_break_indices.contains(&char_index) {
                let break_duration = rng.gen_range(20..=30);
                println!("\n[Pausing for {} seconds to think...]", break_duration);
                thread::sleep(Duration::from_secs(break_duration));
            }
        }

        // --- NEW: Paragraph break logic ---
        if i < num_paragraphs - 1 {
            let break_duration = rng.gen_range(60..=180); // 1-3 minutes
            println!("\n[Taking a {}-second break between paragraphs...]", break_duration);
            thread::sleep(Duration::from_secs(break_duration));
            // Manually re-insert the paragraph break
            enigo.text("\n\n").unwrap();
        }
    }

    println!("\nTyping finished successfully!");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    println!("Reading text from file: {}", args.file_path);
    let text_content = fs::read_to_string(&args.file_path)?;
    type_like_a_human(
        &text_content,
        args.delay,
        args.speed,
        args.typo_rate,
    );
    Ok(())
}

