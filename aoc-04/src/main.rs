use std::iter::zip;

const INPUT_STR: &'static str = include_str!("../input.txt");

fn main() {
    println!("{}", part_one());
    println!("{}", part_two());
}

fn part_one() -> usize {
    solve(input_iter())
}

fn part_two() -> usize {
    let barcode = input_iter().flatten().copied().collect::<Vec<_>>();
    solve([barcode.as_slice()])
}

fn input_iter() -> impl Iterator<Item = &'static [u8]> {
    INPUT_STR.lines().map(|line| line.as_bytes())
}

fn solve<'a, T>(barcodes: T) -> usize
where
    T: IntoIterator<Item = &'a [u8]>,
{
    barcodes
        .into_iter()
        .map(|code| {
            let count = (1..code.len()).find(|&instruction_count| {
                let mut pattern = code[..instruction_count].to_vec();
                for chunk in code.chunks(instruction_count).skip(1) {
                    for (instruction, color) in zip(&mut pattern, chunk) {
                        if *color == b'?' || instruction == color {
                            continue;
                        } else if *instruction == b'?' {
                            *instruction = *color;
                            continue;
                        } else {
                            return false;
                        }
                    }
                }
                return true;
            });

            // No shorter pattern worked, use full length.
            count.unwrap_or(code.len())
        })
        .sum()
}
