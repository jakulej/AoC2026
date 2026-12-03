const TREE: u8 = b'#';

pub fn resolve(input: &[u8]) -> String {
    let map: Vec<Vec<u8>> = input
        .split(|b| b == &b'\n')
        .map(|line| line.to_vec())
        .collect();

    let mut square_count = 0usize;

    for y in 0..map.len() - 1 {
        for x in 0..map[0].len() - 1 {
            if map[x][y] == TREE {
                square_count += count_squares(&map, &x, &y);
            }
        }
    }

    square_count.to_string()
}
fn count_squares(map: &Vec<Vec<u8>>, x: &usize, y: &usize) -> usize {
    let mut squares_count = 0usize;
    for y2 in *y..map.len(){
        for x2 in *x+1..map[0].len(){
            if map[x2][y2] == TREE && is_square(map, x, y, &x2, &y2).unwrap_or(false) {
                squares_count += 1;
                
            }
        }
    }

    squares_count
}
fn is_square(map: &Vec<Vec<u8>>, x: &usize, y: &usize, x2: &usize, y2: &usize) -> Option<bool> {
    let dx = x2 - x;
    let dy = y2 - y;

    let c = (x2.checked_sub(dy)?, y2 + dx);
    let d = (x.checked_sub(dy)?, y + dx);

    if let Some((vortex_c, vortex_d)) = map
        .get(c.0)
        .and_then(|row| row.get(c.1))
        .zip(map.get(d.0).and_then(|row| row.get(d.1)))
    {
        if *vortex_c == TREE && *vortex_d == TREE {
            return Some(true);
        }
    }

    Some(false)
}
