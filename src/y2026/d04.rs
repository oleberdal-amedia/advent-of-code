pub fn fewest_printing_instructions(instructions: &str) -> usize {
    const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total_instructions: usize = 0;
    'barcodes: for barcode in instructions.lines() {
        let mut minimal_instructions: Vec<String> = vec![String::new()];

        for instruction in barcode.chars() {
            if instruction == '?' {
                minimal_instructions = minimal_instructions
                    .iter()
                    .flat_map(|m| COLORS.iter().map(move |c| format!("{m}{c}")))
                    .collect();
            }
            else {
                for minimal_instruction in &mut minimal_instructions {
                    minimal_instruction.push(instruction);
                }
                
            }

            for minimal_instruction in &minimal_instructions {
                if check_minimal_instruction(minimal_instruction, barcode) {
                    total_instructions += minimal_instruction.len();
                    continue 'barcodes;
                }
            }
        }
    }

    return total_instructions;
}

fn check_minimal_instruction(minimal_instruction: &str, instruction: &str) -> bool {
    let pattern: Vec<char> = minimal_instruction.chars().collect();

    for (i, c) in instruction.chars().enumerate() {
        if c == '?' {
            continue;
        } 
        
        if c != pattern[i % pattern.len()] {
            return false;
        }
    }

    return true;
}