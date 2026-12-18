use std::collections::HashMap;
use std::io::{self, Write};

fn main() {
    let mut input = String::from("Deborah Finance");
    let mut company = HashMap::new();
    for word in input.split_whitespace().into_iter() {
        company.insert(
            word, word
        );
    }
    println!("{:?}", company);
}
