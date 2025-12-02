use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let result: (i32, i32) = lines.iter().fold((50, 0), |(acc, zeros), line| {
        let new_pos = new_position(acc, line);
        if new_pos == 0 {
            (new_pos, zeros + 1)
        } else {
            (new_pos, zeros)
        }
    });

    match part {
        Part::A => result.1.to_string(),
        Part::B => {
            let result = "not implemented yet";
            result.to_string()
        }
    }
}

fn new_position(input_dial: i32, command: &str) -> i32 {
    let direction = &command[0..1];
    let count = &command[1..].parse::<i32>().unwrap();

    match direction {
        "L" => to_dial(input_dial - count),
        "R" => to_dial(input_dial + count),
        _ => panic!("Invalid command"),
    }
}
fn to_dial(input_number: i32) -> i32 {
    if input_number < 0 {
        to_dial(input_number + 100)
    } else if (0..=99).contains(&input_number) {
        input_number
    } else {
        to_dial(input_number - 100)
    }
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day1::{new_position, solve};

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "L68".to_string(),
            "L30".to_string(),
            "R48".to_string(),
            "L5".to_string(),
            "R60".to_string(),
            "L55".to_string(),
            "L1".to_string(),
            "L99".to_string(),
            "R14".to_string(),
            "L82".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "3");
    }
    #[test]
    fn test_new_position_to_r_less_than_100() {
        let result = new_position(0, "R10");
        assert_eq!(result, 10);
    }
    #[test]
    fn test_new_position_to_r_more_than_100() {
        let result = new_position(0, "R145");
        assert_eq!(result, 45);
    }
    #[test]
    fn test_new_position_to_l_less_than_100() {
        let result = new_position(0, "L1");
        assert_eq!(result, 99);
    }
    #[test]
    fn test_new_position_to_l_more_than_100() {
        let result = new_position(0, "L132");
        assert_eq!(result, 68);
    }

    #[test]
    fn solve_example_part_b() {
        let result = solve(Part::B, vec![]);
        assert_eq!(result, "not implemented yet");
    }
}
