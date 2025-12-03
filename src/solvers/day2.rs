use crate::Part;

pub fn solve(part: Part, _lines: Vec<String>) -> String {
    match part {
        Part::A => "not implemented yet".to_string(),
        Part::B => "not implemented yet".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day2::solve;

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124".to_string()
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "1227775554");
    }

    #[test]
    fn solve_example_part_b() {
        let example_input = vec![
            "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124".to_string()
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "not implemented yet");
    }
}
