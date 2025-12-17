#[derive(Debug, PartialEq)]
pub enum Direction {
    Right,
    Left,
}

#[derive(Debug, PartialEq)]
pub struct Action {
    pub direction: Direction,
    pub value: i16,
}

pub fn parse_input(filename: &str) -> Vec<Action> {
    let content = std::fs::read_to_string(filename).expect("Failed to read input file");
    parse_lines(&content)
}

pub fn parse_lines(input: &str) -> Vec<Action> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let mut chars = line.chars();
            let direction = match chars.next()? {
                'R' => Direction::Right,
                'L' => Direction::Left,
                _ => return None,
            };
            let value: i16 = match chars.collect::<String>().parse() {
                Ok(num) => num,
                Err(_) => return None,
            };
            Some(Action { direction, value })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_right() {
        let input = "R5";
        let actions = parse_lines(input);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].direction, Direction::Right);
        assert_eq!(actions[0].value, 5);
    }

    #[test]
    fn test_parse_left() {
        let input = "L10";
        let actions = parse_lines(input);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].direction, Direction::Left);
        assert_eq!(actions[0].value, 10);
    }

    #[test]
    fn test_parse_multiple() {
        let input = "R5\nL10\nR3";
        let actions = parse_lines(input);
        assert_eq!(actions.len(), 3);
        assert_eq!(actions[0].value, 5);
        assert_eq!(actions[0].direction, Direction::Right);
        assert_eq!(actions[1].value, 10);
        assert_eq!(actions[1].direction, Direction::Left);
        assert_eq!(actions[2].value, 3);
        assert_eq!(actions[2].direction, Direction::Right);
    }

    #[test]
    fn test_parse_ignores_empty_lines() {
        let input = "R5\n\nL10";
        let actions = parse_lines(input);
        assert_eq!(actions.len(), 2);
    }

    #[test]
    fn test_parse_ignores_invalid_lines() {
        let input = "R5\nINVALID\nL10";
        let actions = parse_lines(input);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].value, 5);
        assert_eq!(actions[1].direction, Direction::Left);
        assert_eq!(actions[1].value, 10);
        assert_eq!(actions[0].direction, Direction::Right);
    }
}
