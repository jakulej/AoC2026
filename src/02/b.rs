use std::{collections::HashMap, print, println};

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

    let mut instructions: HashMap<u8, usize> = HashMap::new();

    input.iter().for_each(|color| {
        *instructions.entry(*color).or_insert(0) += 1;
    });

    input
        .iter()
        .map(|_| {
            let color = rearrange_instruction(&start,&mut instructions,&color_order);
            
            let distance = calc_distance(
                color_order.get(&start).unwrap(),
                color_order.get(&color).unwrap(),
                &color_order.len(),
            );
            start = color;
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
fn rearrange_instruction(
    start: &u8,
    instructions_set: &mut HashMap<u8, usize>,
    color_order: &HashMap<u8, usize>,
) -> u8 {
    let mut vec: Vec<u8> = instructions_set.keys().copied().collect();
    vec.sort_by_key(|a| {
        calc_distance(
            color_order.get(start).unwrap(),
            color_order.get(a).unwrap(),
            &color_order.len(),
        )
    });

    let new_instruction = *vec.last().unwrap();

    let value = instructions_set.get_mut(&new_instruction).unwrap();
    *value -= 1;
    if *value == 0 {
        instructions_set.remove(&new_instruction);
    }

    new_instruction
}
