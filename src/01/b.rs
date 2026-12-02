use std::collections::HashMap;

pub fn resolve(input: &[u8]) -> String {
    let mut counter: HashMap<&[u8], u8> = HashMap::new();
    input.split(|b| b == &b'\n').for_each(|line| {
        *counter.entry(line).or_insert(0) += 1;
    });

    let mut vec: Vec<(&[u8], u8)> = counter.into_iter().collect();
    vec.sort_by(|a, b| b.1.cmp(&a.1));

    vec.into_iter()
        .rev()
        .take(3)
        .map(|(a, _)| char_to_digit(a))
        .product::<usize>()
        .to_string()
}
fn char_to_digit(char: &[u8]) -> usize {
    char.iter()
        .fold(0usize, |acc, &b| acc * 10 + (b - b'0') as usize)
}
