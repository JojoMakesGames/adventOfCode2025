#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Range {
    pub start_value: i64,
    pub end_value: i64,
}

pub fn parse_input(filename: &str) -> Vec<Range> {
    let content = std::fs::read_to_string(filename).expect("Failed to read input file");
    parse_ranges(&content)
}

pub fn parse_ranges(input: &str) -> Vec<Range> {
    input
        .trim()
        .split(',')
        .filter(|range| !range.is_empty())
        .filter_map(|range| {
            let mut range_bounds = range.split('-');
            let start_value: i64 = match range_bounds.next()?.trim().parse() {
                Ok(num) => num,
                Err(_) => return None,
            };
            let end_value: i64 = match range_bounds.next()?.trim().parse() {
                Ok(num) => num,
                Err(_) => return None,
            };
            Some(Range {
                start_value,
                end_value,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_range() {
        let input = "22-45";
        let actions = parse_ranges(input);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].start_value, 22);
        assert_eq!(actions[0].end_value, 45);
    }

    #[test]
    fn test_parse_multiple_ranges() {
        let input = "22-45,50-60,70-80";
        let actions = parse_ranges(input);
        assert_eq!(actions.len(), 3);
        assert_eq!(actions[0].start_value, 22);
        assert_eq!(actions[0].end_value, 45);
        assert_eq!(actions[1].start_value, 50);
        assert_eq!(actions[1].end_value, 60);
        assert_eq!(actions[2].start_value, 70);
        assert_eq!(actions[2].end_value, 80);
    }
}
