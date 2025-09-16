use std::env;
use std::io;
use std::process;

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        return input_line.contains(pattern);
    }
    // Handles match digits with '\d'
    else if pattern == "\\d" {
        return input_line.chars().any(|x| x >= '0' && x <= '9');
    }
    // Handles match word characters with '\w'
    else if pattern == "\\w" {
        return input_line.chars().any(
            |x| x >= '0' && x <= '9'
                || x >= 'a' && x <= 'z'
                || x >= 'A' && x <= 'Z'
                || x == '_'
        );
    }
    // Handles match positive and negative character group with '[]'
    else if pattern.chars().count() >= 1 && pattern.chars().nth(0).unwrap() == '[' {
        let Some(end_pos) = pattern.find(']') else {
            println!("Invalid syntax: square bracket is not closed");
            process::exit(1);
        };
        // Handles negative character group
        if pattern.chars().nth(1).unwrap() == '^' {
            let negative_character_group = &pattern[2..end_pos];
            return input_line.chars().any(
            |x| !negative_character_group.contains(x)
        );
        }
        // Handles positive character group
        let positive_character_group = &pattern[1..end_pos];
        return input_line.chars().any(
            |x| positive_character_group.contains(x)
        );
    }
    else {
        panic!("Unhandled pattern: {}", pattern)
    }
}

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if env::args().nth(1).unwrap() != "-E" {
        println!("Expected first argument to be '-E'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = String::new();

    io::stdin().read_line(&mut input_line).unwrap();

    // Uncomment this block to pass the first stage
    if match_pattern(&input_line, &pattern) {
        process::exit(0)
    } else {
        process::exit(1)
    }
}
