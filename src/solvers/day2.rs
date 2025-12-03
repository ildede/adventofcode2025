use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let ranges: Vec<(&str, &str)> = lines[0]
        .split(",")
        .into_iter()
        .map(|e| {
            if let Some((first, second)) = e.split_once('-') {
                return (first, second);
            } else {
                ("","")
            }
        })
    .collect();
    match part {
        Part::A => {
            let result: usize = ranges
                .iter()
                .map(|(first, second)| {
                    let begin = first.parse::<usize>().unwrap();
                    let end = second.parse::<usize>().unwrap();
                    (begin..=end).map(|id| if is_invalid(id) { id } else { 0 }).sum::<usize>()
                })
                .sum();
            result.to_string()
        },
        Part::B => "not implemented yet".to_string(),
    }
}

fn is_invalid(id: usize) -> bool {
    let id_string = id.to_string();
    if id_string.len() % 2 != 0 {
        false
    } else {
        let (left, right) = id_string.split_at(id_string.len() / 2);
        left == right
    }
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day2::solve;

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124".to_string()
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "1227775554");
    }



    #[test]
    fn solve_example_part_b() {
        let example_input = vec![
            "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124".to_string()
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "not implemented yet");
    }
}
