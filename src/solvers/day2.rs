use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let ranges: Vec<(&str, &str)> = lines[0]
        .split(",")
        .into_iter()
        .map(|e| {
            if let Some((first, second)) = e.split_once('-') {
                return (first, second);
            } else {
                ("", "")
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
                    (begin..=end)
                        .map(|id| if is_invalid_a(id) { id } else { 0 })
                        .sum::<usize>()
                })
                .sum();
            result.to_string()
        }
        Part::B => {
            let result: usize = ranges
                .iter()
                .map(|(first, second)| {
                    let begin = first.parse::<usize>().unwrap();
                    let end = second.parse::<usize>().unwrap();
                    (begin..=end)
                        .map(|id| if is_invalid_b(id) { id } else { 0 })
                        .sum::<usize>()
                })
                .sum();
            result.to_string()
        }
    }
}

fn is_invalid_a(id: usize) -> bool {
    let id_string = id.to_string();
    if id_string.len() % 2 != 0 {
        false
    } else {
        let (left, right) = id_string.split_at(id_string.len() / 2);
        left == right
    }
}

fn is_invalid_b(id: usize) -> bool {
    let id_string = id.to_string();
    let len = id_string.len();
    for pattern_len in 1..=len / 2 {
        if len % pattern_len != 0 {
            continue;
        }

        let pattern = &id_string[0..pattern_len];
        let repetitions = len / pattern_len;

        let is_invalid_pattern = (1..repetitions).all(|i| {
            let start = i * pattern_len;
            let end = start + pattern_len;

            &id_string[start..end] == pattern
        });
        if is_invalid_pattern && repetitions >= 2 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day2::{is_invalid_b, solve};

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
        assert_eq!(result, "4174379265");
    }

    #[test]
    fn test_is_invalid_b_for_all_input_examples_that_are_invalid() {
        assert_eq!(is_invalid_b(11), true);
        assert_eq!(is_invalid_b(22), true);
        assert_eq!(is_invalid_b(99), true);
        assert_eq!(is_invalid_b(111), true);
        assert_eq!(is_invalid_b(999), true);
        assert_eq!(is_invalid_b(1010), true);
        assert_eq!(is_invalid_b(1188511885), true);
        assert_eq!(is_invalid_b(222222), true);
        assert_eq!(is_invalid_b(446446), true);
        assert_eq!(is_invalid_b(38593859), true);
        assert_eq!(is_invalid_b(565656), true);
        assert_eq!(is_invalid_b(824824824), true);
        assert_eq!(is_invalid_b(2121212121), true);
    }
    #[test]
    fn test_is_invalid_b_for_some_input_examples_that_are_valid() {
        assert_eq!(is_invalid_b(18), false);
        assert_eq!(is_invalid_b(101), false);
    }
}
