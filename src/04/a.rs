use std::println;

const ANY_INSTRUCTION: u8 = b'?';

pub fn resolve(input: &[u8]) -> String {
    input
    .split(|b| b == &b'\n')
    .map(|line| {
        get_min_instruction(line)
    })
    .sum::<usize>()
    .to_string()
}
fn get_min_instruction(barcode: &[u8]) -> usize{
    let mut instruction: Vec<u8> = vec![barcode[0]];
    while !is_instruction_correct(&instruction, barcode){
        instruction.push(barcode[instruction.len()]);
    }
    // /println!("Barcode: {:?}, min_instruction: {}",barcode.to_ascii_lowercase(),instruction.len());
    instruction.len()
}
fn is_instruction_correct(instruction: &Vec<u8>, barcode: &[u8]) -> bool {
    let mut instruction = instruction.clone();
    barcode
    .chunks(instruction.len())
    .all(|barcode_chunk|{
        is_barcode_chunk_correct(&mut instruction, barcode_chunk)
    })
}
fn is_barcode_chunk_correct(instruction: &mut Vec<u8>, barcode_chunk: &[u8]) -> bool {
        barcode_chunk.iter().enumerate().all(|(i, color)|{
            if instruction[i] == ANY_INSTRUCTION{
                instruction[i] = *color;
                return true;
            }

        *color==ANY_INSTRUCTION || *color == instruction[i]

        })
}