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
    use crate::solvers::day1::solve;

    #[test]
    fn solve_example_part_a() {
        let result = solve(Part::A, vec![]);
        assert_eq!(result, "not implemented yet");
    }

    #[test]
    fn solve_example_part_b() {
        let result = solve(Part::B, vec![]);
        assert_eq!(result, "not implemented yet");
    }
}
