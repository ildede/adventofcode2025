use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let result: (i32, i32, i32) =
        lines
            .iter()
            .fold((50, 0, 0), |(dial, stop_on_0, click_on_0), line| {
                let new_pos: (i32, i32) = new_position(dial, line);
                if new_pos.0 == 0 {
                    (new_pos.0, stop_on_0 + 1, click_on_0 + new_pos.1)
                } else {
                    (new_pos.0, stop_on_0, click_on_0 + new_pos.1)
                }
            });

    match part {
        Part::A => result.1.to_string(),
        Part::B => result.2.to_string(),
    }
}

fn new_position(input_dial: i32, command: &str) -> (i32, i32) {
    let direction = &command[0..1];
    let count = &command[1..].parse::<i32>().unwrap();

    match direction {
        "L" => {
            // I need to admit that I'm not happy at all with this "-1" solution
            // I feel dumb
            if input_dial == 0 {
                to_dial(input_dial - count, -1)
            } else {
                to_dial(input_dial - count, 0)
            }
        }
        "R" => to_dial(input_dial + count, 0),
        _ => panic!("Invalid command"),
    }
}
fn to_dial(input_number: i32, click_on_0: i32) -> (i32, i32) {
    if input_number < 0 {
        to_dial(input_number + 100, click_on_0 + 1)
    } else if input_number == 0 {
        (input_number, click_on_0 + 1)
    } else if (1..=99).contains(&input_number) {
        (input_number, click_on_0)
    } else if input_number == 100 {
        (0, click_on_0 + 1)
    } else {
        to_dial(input_number - 100, click_on_0 + 1)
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
        assert_eq!(result, (10, 0));
    }
    #[test]
    fn test_new_position_to_r_more_than_100() {
        let result = new_position(0, "R145");
        assert_eq!(result, (45, 1));
    }
    #[test]
    fn test_new_position_to_l_less_than_100() {
        let result = new_position(0, "L1");
        assert_eq!(result, (99, 0));
    }
    #[test]
    fn test_new_position_to_l_more_than_100() {
        let result = new_position(0, "L132");
        assert_eq!(result, (68, 1));
    }
    #[test]
    fn test_new_position_that_arrive_on_0_with_left() {
        let result = new_position(30, "L30");
        assert_eq!(result, (0, 1));
    }
    #[test]
    fn test_new_position_that_arrive_on_0_with_right() {
        let result = new_position(80, "R120");
        assert_eq!(result, (0, 2));
    }
    #[test]
    fn test_new_position_that_from_number_to_number() {
        let result = new_position(98, "R104");
        assert_eq!(result, (2, 2));
    }

    #[test]
    fn test_all_test_positions() {
        let result = new_position(50, "L68");
        assert_eq!(result, (82, 1));

        let result = new_position(82, "L30");
        assert_eq!(result, (52, 0));

        let result = new_position(52, "R48");
        assert_eq!(result, (0, 1));

        let result = new_position(0, "L5");
        assert_eq!(result, (95, 0));

        let result = new_position(95, "R60");
        assert_eq!(result, (55, 1));

        let result = new_position(55, "L55");
        assert_eq!(result, (0, 1));

        let result = new_position(0, "L1");
        assert_eq!(result, (99, 0));

        let result = new_position(99, "L99");
        assert_eq!(result, (0, 1));
    }

    #[test]
    fn solve_example_part_b() {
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
        let result = solve(Part::B, example_input);
        assert_eq!(result, "6");
    }
}
