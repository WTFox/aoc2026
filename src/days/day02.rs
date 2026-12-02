use itertools::Itertools;

pub fn part_one(input: &str) -> usize {
    let mut out = 0;
    let mut color_cycle = ['r', 'o', 'y', 'g', 'b', 'v'].iter().cycle().peekable();
    for c in input.trim().chars() {
        if c == **color_cycle.peek().unwrap() {
            out += 6;
        } else {
            while c != **color_cycle.peek().unwrap() {
                out += 1;
                color_cycle.next();
            }
        }
    }

    out
}

pub fn part_two(_input: &str) -> usize {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "";

    #[test]
    fn test_part_one_example() {
        let result = part_one("roygbv");
        assert_eq!(result, 11);

        let result = part_one("vbgyor");
        assert_eq!(result, 30);

        let result = part_one("vvvvvv");
        assert_eq!(result, 35);
    }

    #[test]
    fn test_part_two_example() {
        let result = part_two(INPUT);
        assert_eq!(result, 42);
    }
}
