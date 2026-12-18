use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt").expect("hello.txt should be present");
    println!("{:?}", greeting_file);
}
