use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    match part {
        Part::A => {
            let result = lines.iter().fold(0, |acc, line| {
                acc + largest_joltage(line).parse::<i32>().unwrap()
            });
            result.to_string()
        }
        Part::B => {
            let result = "not implemented yet";
            result.to_string()
        }
    }
}

fn largest_joltage(battery: &str) -> String {
    let option = largest_number(battery.split_at(battery.len() - 1).0.to_string());
    match option {
        Some(first) => {
            let option1 = largest_number(battery.split_at(first.1 + 1).1.to_string());
            match option1 {
                None => {}
                Some(second) => return format!("{}{}", first.0, second.0),
            }
        }
        None => return "0".to_string(),
    }

    "0".to_string()
}

fn largest_number(input_string: String) -> Option<(String, usize)> {
    for number in (1..=9).rev() {
        for i in 0..input_string.len() {
            let to_check = input_string.chars().nth(i).unwrap();
            if to_check == number.to_string().chars().next().unwrap() {
                return Some((to_check.to_string(), i));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day3::{largest_joltage, largest_number, solve};

    #[test]
    fn test_largest_number() {
        assert_eq!(
            largest_number("987654321111111".to_string()),
            Some(("9".to_string(), 0))
        );
        assert_eq!(
            largest_number("811111111111119".to_string()),
            Some(("9".to_string(), 14))
        );
        assert_eq!(
            largest_number("234234234234278".to_string()),
            Some(("8".to_string(), 14))
        );
        assert_eq!(
            largest_number("818181911112111".to_string()),
            Some(("9".to_string(), 6))
        );
    }

    #[test]
    fn test_largest_joltage() {
        assert_eq!(largest_joltage("987654321111111"), "98");
        assert_eq!(largest_joltage("811111111111119"), "89");
        assert_eq!(largest_joltage("234234234234278"), "78");
        assert_eq!(largest_joltage("818181911112111"), "92");
    }

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "987654321111111".to_string(),
            "811111111111119".to_string(),
            "234234234234278".to_string(),
            "818181911112111".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "357");
    }

    #[test]
    fn solve_example_part_b() {
        let example_input = vec![
            "987654321111111".to_string(),
            "811111111111119".to_string(),
            "234234234234278".to_string(),
            "818181911112111".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "not implemented yet");
    }
}
