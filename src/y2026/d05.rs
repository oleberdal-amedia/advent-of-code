use std::collections::HashSet;


pub fn sum_of_possible_microwave_presses(buttons: String, max_presses: Option<usize>) -> usize {
    let buttons: Vec<&str> = buttons.split_whitespace().map(|b| b.trim_matches(['[', ']'])).collect();

    let mut results: HashSet<usize> = HashSet::new();
    press_buttons(0, &buttons, max_presses, &mut results);

    results.iter().sum()
}

fn press_buttons(display: usize, buttons: &[&str], presses_left: Option<usize>, results: &mut HashSet<usize>) {
    if presses_left == Some(0) {
        return;
    }

    for button in buttons {
        let new_display = perform_button_press(display, button);
        if new_display > 9999 {
            continue;
        } else if presses_left.is_some() || !results.contains(&new_display) {
            results.insert(new_display);
            press_buttons(new_display, buttons, presses_left.map(|presses| presses - 1), results);
        }
    }
}

fn perform_button_press(display: usize, button: &str) -> usize {
    match button {
        "oct" => format!("{display:o}").parse().unwrap(),
        "bksp" => display / 10,
        _ if button.starts_with('*') => display * button[1..].parse::<usize>().unwrap(),
        _ if button.starts_with('/') => display / button[1..].parse::<usize>().unwrap(),
        _ if button.contains("->") => {
            let (from, to) = button.split_once("->").unwrap();
            display.to_string().replace(from, to).parse().unwrap()
        }
        _ if button.parse::<usize>().is_ok() => (display.to_string() + button).parse().unwrap(),
        _ => display,
    }
}