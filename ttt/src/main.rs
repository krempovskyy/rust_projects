use std::collections::HashMap;

fn main() {
    let mut nums = vec![52, 42, 1488, 1488, 69, 67, 228, 228, 228, 1337];

    nums.sort();

    let median = nums.len()/2;

    println!("median: {}", nums[median]);

    let mut nums_map = HashMap::new();

    for i in &nums {
        let count = nums_map.entry(i).or_insert(0);
        *count += 1;
    }

    let mut mode = 0;
    let mut max_count = 0;

    for (num, count) in &nums_map {
        if count > &max_count {
            max_count = *count;
            mode = **num;
        }
    
    }

    println!("mode: {}", mode);



}
