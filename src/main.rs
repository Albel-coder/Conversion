mod converter;
mod io_utils;

fn main() {
    println!("Welcome to my simple conversion application!");
    
    loop {
        let input_base: usize = io_utils::read_base("Please enter your system number (a number from 2 to 36)");
        let number: String = io_utils::read_line("Enter number in your system");
        let output_base: usize = io_utils::read_base("Enter the system in which you want to obtain the result (a number from 2 to 36)");

        let result: Result<String, String> = converter::converter(input_base, output_base, &number);
        match result {
            Ok(value) => println!("Conversion result: {value}"),
            Err(error) => println!("{error}"),
        }

        let input: String = io_utils::read_line("Enter 'continue' to continue converting or enter anything to quit the application");
        if input == "continue" {
            continue;
        }
        else {
            break;
        }
    }    
}
