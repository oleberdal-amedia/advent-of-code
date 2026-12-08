use std::fs;


pub fn calculate_robot_travel_distance() -> usize {
    let robot_instructions: &str = &fs::read_to_string("src/y2026/input/d02.txt").unwrap();
    let waypoints: &str = "roygbv";

    let mut current_waypoint: char = 'r';
    
    let mut distance = 0;
    for char in robot_instructions.chars() {
        distance += (5 + waypoints.find(char).unwrap() - waypoints.find(current_waypoint).unwrap()) % 6 + 1;
        current_waypoint = char;
    }
    
    return distance;
}