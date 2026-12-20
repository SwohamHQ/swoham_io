use std::io::{self, Write};
//Input
pub fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Flush Failed");

    let mut user_input = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");

    user_input.trim().to_string()
}

//Integer converters
pub fn int(value: String) -> i32 {
    value
        .trim()
        .parse::<i32>()
        .expect("Error [int]: invalid integer string")
}

//Long Converters
pub fn long(value: String) -> i64 {
    value
        .trim()
        .parse::<i64>()
        .expect("Error [long]: invalid long string")
}

//Float Converters
pub fn float(value: String) -> f32 {
    value
        .trim()
        .parse::<f32>()
        .expect("Error [float]: invalid float string")
}

//Double Converters
pub fn double(value: String) -> f64 {
    value
        .trim()
        .parse::<f64>()
        .expect("Error [double]: invalid double string")
}
