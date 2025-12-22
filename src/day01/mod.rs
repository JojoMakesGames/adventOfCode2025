mod input;

const MODULO: i16 = 100;
const START_NUM: i16 = 50;

pub fn solve() {
    let actions = input::parse_input("input/01/input_2.txt");
    let (final_result, zero_count) = process_actions(&actions, START_NUM);
    println!("Final result: {}", final_result);
    println!("Times hit zero: {}", zero_count);
}

pub fn process_actions(actions: &[input::Action], start: i16) -> (i16, i16) {
    let mut current_num = start;
    let mut times_passed_zero = 0;

    for action in actions {
        println!(
            "Processing action: {:?} with value {}",
            action.direction, action.value
        );
        match action.direction {
            input::Direction::Right => {
                if action.value >= current_num {
                    times_passed_zero += (action.value - current_num) / MODULO;
                    if current_num != 0 {
                        times_passed_zero += 1;
                    }
                }
                current_num = (current_num - action.value).rem_euclid(MODULO);
            }
            input::Direction::Left => {
                times_passed_zero += (current_num + action.value) / MODULO;
                current_num = (current_num + action.value).rem_euclid(MODULO);
            }
        }
    }

    (current_num, times_passed_zero)
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::{Action, Direction};

    #[test]
    fn test_move_right() {
        let actions = vec![Action {
            direction: Direction::Right,
            value: 10,
        }];
        let (result, _) = process_actions(&actions, 50);
        assert_eq!(result, 40);
    }

    #[test]
    fn test_move_left() {
        let actions = vec![Action {
            direction: Direction::Left,
            value: 10,
        }];
        let (result, _) = process_actions(&actions, 50);
        assert_eq!(result, 60);
    }

    #[test]
    fn test_wrap_around_right() {
        let actions = vec![Action {
            direction: Direction::Right,
            value: 60,
        }];
        let (result, _) = process_actions(&actions, 50);
        assert_eq!(result, 90);
    }

    #[test]
    fn test_wrap_around_left() {
        let actions = vec![Action {
            direction: Direction::Left,
            value: 60,
        }];
        let (result, _) = process_actions(&actions, 50);
        assert_eq!(result, 10);
    }

    #[test]
    fn test_hit_zero() {
        let actions = vec![Action {
            direction: Direction::Right,
            value: 50,
        }];
        let (result, times_passed_zero) = process_actions(&actions, 50);
        assert_eq!(result, 0);
        assert_eq!(times_passed_zero, 1);
    }

    #[test]
    fn test_passed_zero_multiple_times_right() {
        let actions = vec![Action {
            direction: Direction::Right,
            value: 525,
        }];
        let (result, times_passed_zero) = process_actions(&actions, 50);
        assert_eq!(result, 25);
        assert_eq!(times_passed_zero, 5);
    }

    #[test]
    fn test_passed_zero_multiple_times_left() {
        let actions = vec![Action {
            direction: Direction::Left,
            value: 525,
        }];
        let (result, times_passed_zero) = process_actions(&actions, 50);
        assert_eq!(result, 75);
        assert_eq!(times_passed_zero, 5);
    }

    #[test]
    fn test_multiple_actions() {
        let actions = vec![
            Action {
                direction: Direction::Right,
                value: 10,
            },
            Action {
                direction: Direction::Left,
                value: 5,
            },
        ];
        let (result, _) = process_actions(&actions, 50);
        assert_eq!(result, 45);
    }
}
