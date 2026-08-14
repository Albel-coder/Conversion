const DIGITS: [char; 36] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i',
    'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
];

pub fn converter(input_base: usize, output_base: usize, number: &str) -> Result<String, String> {
    let digits: &str = "0123456789abcdefghijklmnopqrstuvwxyz";
    let mut decimal: usize = 0;
    let number_bytes: std::str::Chars<'_> = number.chars();

    // convert to decimal number
    for character in number_bytes {
        let digit: usize = digits
            .find(character)
            .ok_or_else(|| format!("Invalid character {} for base {}", character, input_base))?;
        decimal = decimal
            .checked_mul(input_base)
            .and_then(|v| v.checked_add(digit))
            .ok_or("Overflow during conversion to decimal")?;
        if digit >= input_base {
            return Err(format!(
                "For {} base system '{}' is invalid",
                input_base, digit
            ));
        }
    }

    // convert to user base system
    if (decimal == 0) {
        return Ok("0".to_string());
    } else {
        let mut result: String = String::new();
        while (decimal > 0) {
            result.push(DIGITS[decimal % output_base]);
            decimal /= output_base;
        }
        let result: String = result.chars().rev().collect();
        return Ok(result);
    }
}
