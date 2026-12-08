mod y2026;

use y2026::*;

fn main() {
    println!("Advent of Code");
    println!("2026");
    println!("Day 1, pt.1: {}", d01::find_id_multiplication().0);
    println!("Day 1, pt.2: {}", d01::find_id_multiplication().1);
    println!("Day 2, pt.1: {}", d02::calculate_robot_travel_distance());
}