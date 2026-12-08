use std::collections::HashMap;


pub fn find_id_multiplication(ids: String) -> (usize, usize) {
    let mut id_count: HashMap<usize, usize> = HashMap::new();
    for id in ids.lines() {
        *id_count.entry(id.parse().unwrap()).or_insert(0) += 1;
    }
    
    let mut sorted: Vec<(usize, usize)> = id_count.into_iter().collect();
    sorted.sort_by_key(|item| item.1);

    let ids = sorted.into_iter().map(|vec| vec.0);
    let least_frequent_ids = ids.clone().take(3).product();
    let most_frequesnt_ids = ids.rev().take(3).product();

    return (most_frequesnt_ids, least_frequent_ids);
}