use std::io;

fn main() {
    let mut name : String = String::new();
    println!("What is your name?");
    io::stdin().read_line(&mut name).expect("Failed to read the input.");
    println!("Your name is {}.", name);
}
