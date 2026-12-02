use std::collections::HashMap;

pub fn resolve(input: &[u8]) -> String {
    let color_order: HashMap<u8, usize> = HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ]);
    let mut start = b'r';

    input
        .iter()
        .map(|color| {
            let distance = calc_distance(
                color_order.get(&start).unwrap(),
                color_order.get(color).unwrap(),
                &color_order.len(),
            );
            start = *color;
            distance
        })
        .sum::<usize>()
        .to_string()
}
fn calc_distance(start: &usize, destination: &usize, len: &usize) -> usize {
    if start == destination {
        return *len;
    }
    (destination + len - start) % len
}
