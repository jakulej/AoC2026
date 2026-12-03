mod a;
mod b;

const EXAMPLE: &[u8] = include_bytes!("example.txt");
const EXAMPLE2: &[u8] = include_bytes!("example2.txt");
const EXAMPLE3: &[u8] = include_bytes!("example3.txt");
const INPUT: &[u8] = include_bytes!("input");
const DAY: &str = "Day 3";

fn main() {
    println!("{}\nTask A:",DAY);
    println!("Example: {}",a::resolve(EXAMPLE));
    println!("Input: {}",a::resolve(INPUT));

    println!("\nTask B:");
    println!("Example2: {}/5",b::resolve(EXAMPLE2));
    println!("Example3: {}/6",b::resolve(EXAMPLE3));
    println!("Input: {}",b::resolve(INPUT));
}
