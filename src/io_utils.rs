use colored::*;
use std::io;

pub fn read_line(message: &str, explanation: Option<&str>) -> String {
    loop {
        let mut input: String = String::new();
        println!(
            "{} {}",
            message.white(),
            explanation.unwrap_or("").white().dimmed()
        );
        if io::stdin().read_line(&mut input).is_err() {
            println!("{}", "Error reading line, please try again!".red());
            continue;
        }

        let trimmed: String = input.trim().to_lowercase();
        if !trimmed.is_empty() {
            return trimmed;
        }
        println!("{}", "Input cannot be empty!".red());
    }
}

pub fn read_base(message: &str, explanation: Option<&str>) -> usize {
    loop {
        let base: usize = match read_line(message, explanation).parse() {
            Ok(num) => num,
            Err(_) => {
                println!(
                    "{}",
                    "Your input is not valid! Please enter the number!".red()
                );
                continue;
            }
        };

        if base < 2 || base > 36 {
            println!("{}", "Base must be between 2 and 36!".red());
            continue;
        }
        return base;
    }
}
