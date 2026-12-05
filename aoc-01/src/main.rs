use std::collections::HashMap;

const INPUT_STR: &'static str = include_str!("../input.txt");

fn main() {
    let occurrences = sorted_occurrences();
    println!("{}", solve(&occurrences[occurrences.len() - 3..]));
    println!("{}", solve(&occurrences[..3]));
}

fn sorted_occurrences() -> Vec<(&'static str, u32)> {
    let mut occurrences = HashMap::<&str, u32>::new();
    for label in INPUT_STR.lines() {
        *occurrences.entry(label).or_default() += 1;
    }

    let mut occurrences = occurrences.into_iter().collect::<Vec<_>>();
    occurrences.sort_unstable_by_key(|(_, v)| *v);
    occurrences
}

fn solve(occurrences: &[(&str, u32)]) -> u32 {
    occurrences
        .iter()
        .map(|(k, _)| k.parse::<u32>().unwrap())
        .product()
}
