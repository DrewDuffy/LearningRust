fn main() {
    let string = String::from("apple");
    let mut result = String::new();
    
    let mut chars = string.chars();
//    println!("{chars:?}");
    let first_char = chars.next().unwrap();

    if first_char == 'a' || first_char == 'e' || first_char == 'i' || first_char == 'o' || first_char == 'u' {
        println!("First char is vowel");
        result.push_str(&string);
        result.push_str("-hay");

    } else {
        println!("First char is not a vowel");
        for i in chars {
            result.push(i);
        }
        result.push('-');
        result.push(first_char);
        result.push_str("ay");

    }

    println!("{}", result);
}
