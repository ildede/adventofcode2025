use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    match part {
        Part::A => {
            let (_, removed) = remove_papers_rolls(&lines);
            removed.to_string()
        }
        Part::B => {
            let mut modified_input = lines.clone();
            let mut finished = false;
            let mut sum = 0;
            while !finished {
                let result = remove_papers_rolls(&modified_input);
                if result.1 == 0 {
                    finished = true;
                } else {
                    modified_input = result.0;
                    sum += result.1;
                }
            }
            sum.to_string()
        }
    }
}

fn remove_papers_rolls(lines: &[String]) -> (Vec<String>, u32) {
    let mut modified_input = lines.to_owned();
    let mut sum: u32 = 0;
    for (line_number, line) in lines.iter().enumerate() {
        for (column_number, ch) in line.chars().enumerate() {
            if ch == '@' {
                let count = count_adiacent_paper_roll(line_number, column_number, lines.to_owned());
                if count < 4 {
                    modified_input[line_number]
                        .replace_range(column_number..column_number + 1, ".");
                    sum += 1;
                }
            }
        }
    }
    (modified_input, sum)
}

fn count_adiacent_paper_roll(line: usize, column: usize, lines: Vec<String>) -> u32 {
    let mut sum: u32 = 0;
    if line > 0 {
        sum += match lines.get(line - 1) {
            None => 0,
            Some(l) => {
                if column > 0 && l.chars().nth(column - 1).unwrap_or('.') == '@' {
                    1
                } else {
                    0
                }
            }
        };
        sum += match lines.get(line - 1) {
            None => 0,
            Some(l) => {
                if l.chars().nth(column).unwrap_or('.') == '@' {
                    1
                } else {
                    0
                }
            }
        };
        sum += match lines.get(line - 1) {
            None => 0,
            Some(l) => {
                if l.chars().nth(column + 1).unwrap_or('.') == '@' {
                    1
                } else {
                    0
                }
            }
        };
    }

    sum += match lines.get(line) {
        None => 0,
        Some(l) => {
            if column > 0 && l.chars().nth(column - 1).unwrap_or('.') == '@' {
                1
            } else {
                0
            }
        }
    };
    sum += match lines.get(line) {
        None => 0,
        Some(l) => {
            if l.chars().nth(column + 1).unwrap_or('.') == '@' {
                1
            } else {
                0
            }
        }
    };
    sum += match lines.get(line + 1) {
        None => 0,
        Some(l) => {
            if column > 0 && l.chars().nth(column - 1).unwrap_or('.') == '@' {
                1
            } else {
                0
            }
        }
    };
    sum += match lines.get(line + 1) {
        None => 0,
        Some(l) => {
            if l.chars().nth(column).unwrap_or('.') == '@' {
                1
            } else {
                0
            }
        }
    };
    sum += match lines.get(line + 1) {
        None => 0,
        Some(l) => {
            if l.chars().nth(column + 1).unwrap_or('.') == '@' {
                1
            } else {
                0
            }
        }
    };

    sum
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day4::{count_adiacent_paper_roll, remove_papers_rolls, solve};

    #[test]
    fn test_count_adiacent_paper_roll() {
        let input = vec!["...".to_string(), ".@.".to_string(), "...".to_string()];
        assert_eq!(count_adiacent_paper_roll(1, 1, input), 0);
        let input = vec!["@@@".to_string(), "@@@".to_string(), "@@@".to_string()];
        assert_eq!(count_adiacent_paper_roll(1, 1, input), 8);

        let input = vec!["@@.".to_string(), "@@.".to_string(), "...".to_string()];
        assert_eq!(count_adiacent_paper_roll(0, 0, input), 3);
    }

    #[test]
    fn test_remove_papers_rolls() {
        let input = vec!["...".to_string(), ".@.".to_string(), "...".to_string()];
        let expected_output = vec!["...".to_string(), "...".to_string(), "...".to_string()];
        assert_eq!(remove_papers_rolls(&input), (expected_output, 1));
    }

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "..@@.@@@@.".to_string(),
            "@@@.@.@.@@".to_string(),
            "@@@@@.@.@@".to_string(),
            "@.@@@@..@.".to_string(),
            "@@.@@@@.@@".to_string(),
            ".@@@@@@@.@".to_string(),
            ".@.@.@.@@@".to_string(),
            "@.@@@.@@@@".to_string(),
            ".@@@@@@@@.".to_string(),
            "@.@.@@@.@.".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "13");
    }

    #[test]
    fn solve_example_part_b() {
        let example_input = vec![
            "..@@.@@@@.".to_string(),
            "@@@.@.@.@@".to_string(),
            "@@@@@.@.@@".to_string(),
            "@.@@@@..@.".to_string(),
            "@@.@@@@.@@".to_string(),
            ".@@@@@@@.@".to_string(),
            ".@.@.@.@@@".to_string(),
            "@.@@@.@@@@".to_string(),
            ".@@@@@@@@.".to_string(),
            "@.@.@@@.@.".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "43");
    }
}
