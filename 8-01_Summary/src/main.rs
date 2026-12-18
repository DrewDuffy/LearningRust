use std::collections::HashMap;

fn find_median(nums: &[i32]) ->  Option<f64> {
    if nums.is_empty() {
        return None;
    }

    let mut sorted = nums.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;

    if sorted.len() % 2 == 1 {
        Some(sorted[mid] as f64)
    } else {
        Some((sorted[mid - 1] as f64 + sorted[mid] as f64) / 2.0)
    }
}

pub fn find_mode(nums: &[i32]) -> Option<i32> {
    let mut nums_count = HashMap::new();
    for &num in nums {
        let count = nums_count.entry(num).or_insert(0);
        *count +=1;
    }
    let max_key = nums_count.iter().max_by_key(|entry| entry.1).map(|(&k, _v)| k);
    max_key
}


fn main() {

    let v = vec![1, 6, 2, 4, 3, 3,  5, 7, 1, 5, 5, 5, 5, 5, 5, 5, 5, 1, 2, 6, 8, 8, 8, 12, 45, 12, 123 , 10, 1, 2, 1, 7, 1, 93, 12, 11, 1, 12, 96, 53, 12, 15, 12, 1, 12, 1, 1, 1, 1, 9];
    println!("mode is: {:?}", find_mode(&v).unwrap_or(0));
    println!("median is: {:?}", find_median(&v).unwrap_or(0.0));

}
