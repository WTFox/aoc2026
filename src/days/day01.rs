use itertools::Itertools;

fn process_input(input: &str) -> Vec<usize> {
    input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .parse::<usize>()
                .expect("couldn't parse integer from line")
        })
        .collect()
}

pub fn part_one(input: &str) -> usize {
    process_input(input)
        .iter()
        .counts()
        .iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .map(|(&id, _count)| id)
        .take(3)
        .product()
}

pub fn part_two(input: &str) -> usize {
    process_input(input)
        .iter()
        .counts()
        .iter()
        .sorted_by(|a, b| Ord::cmp(&a.1, &b.1))
        .map(|(&id, _count)| id)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_one_example() {
        let result = part_one(INPUT);
        assert_eq!(result, 186276);
    }

    #[test]
    fn test_part_two_example() {
        let result = part_two(INPUT);
        assert_eq!(result, 193050);
    }
}
