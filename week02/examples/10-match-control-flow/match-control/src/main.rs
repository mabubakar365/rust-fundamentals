use std::io;

fn main() {
    println!("Please enter a greeting:");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read input");

    // use of match expression to pattern match against variable "name"
    match name.trim() {
        "Good Bye" => println!("Sorry to see you go."),
        "Hello" | "HELLO" | "hello" | "HeLlO" => println!("Hi, nice to meet you!"),
        "How are you?" => println!("I'm doing well!"),
        "Good morning" => println!("Hi! Good morning to you too!"),
        "Good evening" => println!("Hi! Good evening to you too!"),
        _ => println!("I can't find a greeting, good bye."),
    }
}

