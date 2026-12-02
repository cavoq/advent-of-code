use std::fs;
use std::collections::HashMap;

fn solve(input_path: &str) {
    let numbers: Vec<i32> = fs
        ::read_to_string(input_path)
        .expect("failed to read input file")
        .split_whitespace()
        .map(|value| value.parse::<i32>().expect("invalid integer"))
        .collect();

    let mut map: HashMap<i32, i32> = HashMap::new();
    for &number in &numbers {
        *map.entry(number).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = map.into_iter().collect();
    ranked.sort_unstable_by_key(|&(number, count)| (std::cmp::Reverse(count), number));

    let top_three: Vec<_> = ranked
        .into_iter()
        .take(3)
        .map(|(number, _count)| number)
        .collect();

    let result: i128 = top_three.iter().copied().map(i128::from).product();
    println!("Result: {result}");
}

fn main() {
    let input_path = std::env::args().nth(1).expect("Usage: ./day1 <input-file>");

    solve(&input_path);
}
