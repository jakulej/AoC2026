const TREE: u8 = b'#';

pub fn resolve(input: &[u8]) -> String {
    let map: Vec<Vec<u8>> = input
        .split(|b| b == &b'\n')
        .map(|line| line.to_vec())
        .collect();

    let mut square_count = 0usize;

    for y in 0..map.len()-1{
        for x in 0..map[0].len()-1{
            if map[x][y] == TREE {
                square_count += count_squares(&map, &x, &y);
            }
        }
    }

    square_count.to_string()
}
fn count_squares(map: &Vec<Vec<u8>>, x: &usize, y: &usize) -> usize {
    let (mut i, mut squares_count) = (1usize,0usize);
while let Some(((xfield, yfield), zfield)) = map
    .get(x + i)
    .and_then(|row| row.get(*y))
    .zip(
        map.get(*x)
            .and_then(|row| row.get(y + i))
    ).zip(
        map.get(*x + i)
            .and_then(|row| row.get(y + i))
    )
{
    if *xfield == TREE && *yfield == TREE && *zfield ==TREE{
        squares_count +=1;
    }
    i+=1;
}
    squares_count
}