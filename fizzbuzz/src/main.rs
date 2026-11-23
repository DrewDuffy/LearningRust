use std::io::{self, Write};

fn fizzbuzz(i: u32) {
    if i % 3 == 0 && i % 5 == 0 {
        println!("FizzBuzz!");
    } else if i % 3 == 0 {
        println!("Fizz!");
    } else if i % 5 == 0 {
        println!("Buzz!");
    } else {
        println!("{}", i);
    }
}
fn main() {
    print!("Enter a number: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");

    let num: u32 = input
        .trim()
        .parse()
        .expect("Please enter a positive number");

    fizzbuzz(num);
}
