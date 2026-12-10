pub fn fewest_printing_instructions(instructions: String) -> usize {
    instructions.lines().map(shortest_pattern).sum()
}

fn shortest_pattern(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|length| fits_pattern_length(barcode, *length))
        .unwrap()
}

fn fits_pattern_length(barcode: &str, length: usize) -> bool {
    let mut pattern: Vec<char> = vec!['?'; length];
    for (i, color) in barcode.chars().enumerate() {
        if color == '?' {
            continue;
        }
        let slot = &mut pattern[i % length];
        if *slot == '?' {
            *slot = color;
        } else if *slot != color {
            return false;
        }
    }
    true
}