use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;


pub fn find_id_multiplication() -> (usize, usize) {
    let input_file = "src/y2026/input/d01.txt";
    let content = fs::read_to_string(input_file).expect(&format!("Failed to read {input_file}"));

    let mut id_count: HashMap<usize, usize> = HashMap::new();
    for id in content.lines() {
        *id_count.entry(id.parse().unwrap()).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = id_count.into_iter().collect();

    sorted.sort_by_key(|item| item.1);
    let least_frequent_ids = sorted[0].0 * sorted[1].0 * sorted[2].0;
    
    sorted.sort_by_key(|item| Reverse(item.1));
    let most_frequesnt_ids = sorted[0].0 * sorted[1].0 * sorted[2].0;

    return (most_frequesnt_ids, least_frequent_ids);
}