use std::io;

fn read_line(message: &str) -> String {
    let mut input: String = String::new();
    loop {
        println!("{message}");
        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading line, please try again!");
            input.clear();
            continue;
        }

        let trimmed: String = input.trim().to_lowercase();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
        println!("Input cannot be empty!");
    }
}

fn read_base(message: &str) -> usize {
    loop {
        let base: usize = match read_line(message).parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Your input is not valid! Please enter the number!");
                continue;
            },
        };

        if base < 2 || base > 16 {
            println!("Base must be between 2 and 16!");
            continue;
        }
        return base;
    }
}

fn converter(input_base: usize, output_base: usize, number: String) -> Result<String, String> {
    let digits: &str = "0123456789abcdef";
    let mut decimal: usize = 0;
    let number_bytes: std::str::Chars<'_> = number.chars();

    // convert to decimal number
    for character in number_bytes {
        let digit: usize = digits.find(character)
        .ok_or_else(|| format!("Invalid character {} for base {}", character, input_base))?;
        decimal = decimal.checked_mul(input_base).and_then(|v| v.checked_add(digit))
        .ok_or("Overflow during conversion to decimal")?;
    }

    // convert to user base system
    if (decimal == 0) {
        return Ok("0".to_string());
    } else {
        let mut result: String = String::new();
        while (decimal > 0) {
            result.push(digits
                    .chars()
                    .nth(decimal % output_base)
                    .unwrap_or_default(),
            );
            decimal /= output_base;
        }
        let result: String = result.chars().rev().collect();
        return Ok(result);
    }
}

fn main() {
    println!("Welcome to my simple conversion application!");
    
    loop {
        let input_base: usize = read_base("Please enter your system number (a number from 2 to 16)");
        let number: String = read_line("Enter number in your system");
        let output_base: usize = read_base("Enter the system in which you want to obtain the result (a number from 2 to 16)");

        let result: Result<String, String> = converter(input_base, output_base, number);
        match result {
            Ok(value) => println!("Conversion result: {value}"),
            Err(error) => println!("{error}"),
        }

        let input: String = read_line("Enter 'continue' to continue converting or enter anything to quit the application");
        if input == "continue" {
            continue;
        }
        else {
            return;
        }
    }    
}
