use crate::Part;

pub fn solve(part: Part, _lines: Vec<String>) -> String {
    match part {
        Part::A => {
            let result = "not implemented yet";
            result.to_string()
        }
        Part::B => {
            let result = "not implemented yet";
            result.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day3::solve;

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
