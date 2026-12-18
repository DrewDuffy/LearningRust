fn main() {
    let mut tester = String::from("this is a test");

    let mut word = tester.split_whitespace();
    println!("{}", tester);
    println!("{:?}", word.next().unwrap());


}
