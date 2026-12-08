pub fn calculate_robot_travel_distance(robot_instructions: &str) -> usize {
    let waypoints: &str = "roygbv";
    let mut current_waypoint: char = 'r';

    let mut distance = 0;
    
    for char in robot_instructions.chars() {
        distance += (5 + waypoints.find(char).unwrap() + 5 - waypoints.find(current_waypoint).unwrap()) % 6 + 1;
        current_waypoint = char;
    }
    
    return distance;
}

pub fn generate_longest_path(robot_instructions: &str) -> &str {
    let mut chars: Vec<char> = robot_instructions.chars().collect();

    chars.sort_by_key(|&c| "rvbgyo".find(c));
    
    return chars.into_iter().collect::<String>().leak();
}