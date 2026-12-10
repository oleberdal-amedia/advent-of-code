mod y2026;

use std::{env, fs};

use y2026::*;


fn main() {
    let run_command: String = env::args().nth(1).unwrap_or_default();

    println!("Advent of Code");
    println!("2026");
    if run_command == "all" {
        println!("Day 1, pt.1: {}", d01::find_id_multiplication(fs::read_to_string("src/y2026/input/d01.txt").unwrap()).0);
        println!("Day 1, pt.2: {}", d01::find_id_multiplication(fs::read_to_string("src/y2026/input/d01.txt").unwrap()).1);
        println!("Day 2, pt.1: {}", d02::calculate_robot_travel_distance(&fs::read_to_string("src/y2026/input/d02.txt").unwrap()));
        println!("Day 2, pt.2: {}", d02::calculate_robot_travel_distance(&d02::generate_longest_path(&fs::read_to_string("src/y2026/input/d02.txt").unwrap())));
        println!("Day 3, pt.1: {}", d03::count_tree_squares(fs::read_to_string("src/y2026/input/d03.txt").unwrap()));
        println!("Day 3, pt.2: {}", d03::count_omnidirectional_tree_squares(fs::read_to_string("src/y2026/input/d03.txt").unwrap()));
        println!("Day 4, pt.1: {}", d04::fewest_printing_instructions(fs::read_to_string("src/y2026/input/d04.txt").unwrap()));
        println!("Day 4, pt.2: {}", d04::fewest_printing_instructions(fs::read_to_string("src/y2026/input/d04.txt").unwrap().replace('\n', "")));
        println!("Day 5, pt.1: {}", d05::sum_of_possible_microwave_presses(fs::read_to_string("src/y2026/input/d05.txt").unwrap(), Some(3)));
        println!("Day 5, pt.2: {}", d05::sum_of_possible_microwave_presses(fs::read_to_string("src/y2026/input/d05.txt").unwrap(), None));
    }
    // println!("Day 6, pt.1: {}", d06::main(fs::read_to_string("src/y2026/input/test.txt").unwrap()));
}