mod converter;
mod io_utils;
use colored::Colorize;

fn main() {
    println!("Welcome to my simple conversion application!");

    loop {
        let input_base: usize = io_utils::read_base(
            "Please enter your system number",
            Some("(a number from 2 to 36)"),
        );
        let number: String = io_utils::read_line("Enter number in your system", None);
        let output_base: usize = io_utils::read_base(
            "Enter the system in which you want to obtain the result",
            Some("(a number from 2 to 36)"),
        );

        let result: Result<String, String> = converter::converter(input_base, output_base, &number);
        match result {
            Ok(value) => println!("Conversion result: {value}"),
            Err(error) => println!("{}", error.red()),
        }

        loop {
            let input: String = io_utils::read_line(
                "Enter 'continue' to continue converting or enter 'quit' to quit the application",
                None,
            );
            if input == "continue" {
                break;
            } else if input == "quit" {
                return;
            } else {
                println!("'{}' {}", input, "is invalid command!".red());
            }
        }
    }
}
