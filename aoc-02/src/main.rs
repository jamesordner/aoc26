const INPUT_STR: &'static str = include_str!("../input.txt");
const NUM_WAYPOINTS: usize = 6;

fn main() {
    println!("{}", part_one());
    println!("{}", part_two());
}

fn part_one() -> usize {
    let mut dist = 0;
    let mut position = 0;
    for next in input_iter() {
        dist += if next > position {
            next - position
        } else {
            next + NUM_WAYPOINTS - position
        };
        position = next;
    }
    dist
}

fn part_two() -> usize {
    // Count number of each category.
    let counts = input_iter().fold([0; NUM_WAYPOINTS], |mut acc, i| {
        acc[i] += 1;
        acc
    });

    let mut dist = 0;
    let mut position = NUM_WAYPOINTS;
    let mut prev_position = position;
    while position > 0 {
        let mut count = counts[position % NUM_WAYPOINTS];
        if position != prev_position {
            dist += NUM_WAYPOINTS - (prev_position - position);
            count -= 1;
        }
        // Moving to the same position is a distance of NUM_POSITIONS.
        dist += count * NUM_WAYPOINTS;
        // Move to the next position.
        prev_position = position;
        loop {
            position -= 1;
            if position == 0 || counts[position] > 0 {
                break;
            }
        }
    }
    dist
}

fn input_iter() -> impl Iterator<Item = usize> {
    INPUT_STR
        .trim()
        .as_bytes()
        .iter()
        .copied()
        .map(|byte| match byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        })
}
