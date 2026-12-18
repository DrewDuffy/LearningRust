fn main () {
    use std::collections::HashMap;

    let mut items = HashMap::new();
    items.insert("apple", 3);
    items.insert("banana", 5);

    // Note the nested tuple destructuring: (index, (key, value))
    for (i, (key, val)) in items.iter().enumerate() {
        println!("Item #{}: {} => {}", i, key, val);
    }
}
