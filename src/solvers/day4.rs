use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    match part {
        Part::A => {
            let mut sum: u32 = 0;
            for (line_number, line) in lines.iter().enumerate() {
                for (column_number, ch) in line.chars().enumerate() {
                    if ch == '@' {
                        let count =
                            count_adiacent_paper_roll(line_number, column_number, lines.clone());
                        if count < 4 {
                            sum += 1;
                        }
                    }
                }
            }
            sum.to_string()
        }
        Part::B => "not implemented yet".to_string(),
    }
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
    use crate::solvers::day4::{count_adiacent_paper_roll, solve};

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
        assert_eq!(result, "not implemented yet");
    }
}
