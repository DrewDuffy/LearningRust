fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);
    v.push(5);
    v.push(9);

    println!("{:?}", v);

    v.pop();
    v.pop();
    v.pop();

    println!("{:?}", v);

    let third = &v[2];
    println!("The third element is {:?}", third);

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element"),

    }
}
