pub fn count_tree_squares(tree_map: String) -> usize {
    let rows: Vec<&str> = tree_map.lines().collect();
    let size = rows.len();

    let mut tree_squares_count: usize = 0;

    for (row_counter, row) in rows.iter().enumerate() {
        let mut tree_locations: Vec<usize> = Vec::new();

        for (counter, growth) in row.chars().enumerate() {
            if growth == '#' {
                for &location in tree_locations.iter() {
                    let delta: usize = counter - location;
                    if row_counter + delta >= size {
                        continue;
                    }
                    
                    if rows[row_counter + delta].chars().nth(counter).unwrap() != '#'  {
                        continue;
                    }

                    if rows[row_counter + delta].chars().nth(location).unwrap() != '#' {
                        continue;
                    }

                    tree_squares_count += 1;
                }

                tree_locations.push(counter);
            }
        }
    }

    return tree_squares_count;
}

pub fn count_omnidirectional_tree_squares(tree_map: String) -> usize {
    let rows: Vec<&str> = tree_map.lines().collect();
    let size: isize = rows.len() as isize;

    let mut tree_squares_count: usize = 0;


    let mut tree_locations: Vec<(isize, isize)> = Vec::new();
    for (row_counter, row) in rows.iter().enumerate() {
        let row_counter = row_counter as isize;

        for (counter, growth) in row.chars().enumerate() {
            let counter = counter as isize;

            if growth == '#' {
                for &(x, y) in tree_locations.iter() {
                    let delta_x: isize = counter - x;
                    let delta_y: isize = row_counter - y;
                    
                    if delta_x <= 0 {
                        continue;
                    }
                    if row_counter + delta_x >= size || y + delta_x >= size || x - delta_y >= size || counter - delta_y >= size {
                        continue;
                    }
                    if x - delta_y < 0 || counter - delta_y < 0 {
                        continue;
                    }
                    
                    if rows[(y + delta_x) as usize].chars().nth((x - delta_y) as usize).unwrap() != '#'  {
                        continue;
                    }

                    if rows[(row_counter + delta_x) as usize].chars().nth((counter - delta_y) as usize).unwrap() != '#' {
                        continue;
                    }
                    
                    tree_squares_count += 1;
                }

                tree_locations.push((counter, row_counter));
            }
        }
    }

    return tree_squares_count;
}