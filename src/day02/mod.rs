mod input;

#[cfg(test)]
use mockall::automock;

pub fn solve() {
    let ranges = input::parse_input("input/02/input_2.txt");

    let validator = DefaultValidator;
    let invalid_values: i64 = ranges.iter().determine_invalid_values(&validator).sum();
    println!("Sum of invalid values: {}", invalid_values);
}

#[cfg_attr(test, automock)]
trait Validator {
    fn is_invalid_value(&self, value: i64) -> bool;
}

struct DefaultValidator;

impl Validator for DefaultValidator {
    fn is_invalid_value(&self, value: i64) -> bool {
        is_invalid_value(value)
    }
}

trait InvalidValueExt<'a>: Iterator<Item = &'a input::Range> + Sized
where
    Self: 'a,
{
    fn determine_invalid_values(
        self,
        validator: &'a dyn Validator,
    ) -> impl Iterator<Item = i64> + 'a {
        self.flat_map(|range| range.start_value..=range.end_value)
            .filter(move |&value| validator.is_invalid_value(value))
    }
}

impl<'a, I> InvalidValueExt<'a> for I where I: Iterator<Item = &'a input::Range> + 'a {}

/// Returns true if the value consists of a repeated pattern of digits.
fn is_invalid_value(value: i64) -> bool {
    let chars: Vec<char> = value.to_string().chars().collect();

    (1..=chars.len() / 2)
        .filter(|&pattern_len| chars.len() % pattern_len == 0)
        .any(|pattern_len| {
            let pattern = &chars[..pattern_len];
            chars.chunks(pattern_len).all(|chunk| chunk == pattern)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_invalid_value() {
        let test_cases = vec![
            (5, false),
            (22, true),
            (11, true),
            (555, true),
            (123123123, true),
            (20, false),
            (5050, true),
        ];
        for (value, expected) in test_cases {
            assert_eq!(
                is_invalid_value(value),
                expected,
                "Failed for value: {}",
                value
            );
        }
    }

    #[test]
    fn test_determine_invalid_values() {
        let ranges = vec![
            input::Range {
                start_value: 10,
                end_value: 25,
            },
            input::Range {
                start_value: 100,
                end_value: 150,
            },
        ];

        let mut mock_validator = MockValidator::new();

        mock_validator
            .expect_is_invalid_value()
            .times(67)
            .returning(|_| false);

        let count = ranges
            .iter()
            .determine_invalid_values(&mock_validator)
            .count();

        assert_eq!(count, 0);
    }
}
