use std::array::from_fn;

const INPUT_STR: &'static str = include_str!("../input.txt");
const SIZE: isize = 141;

type TreeGrid = [[bool; SIZE as usize]; SIZE as usize];
type Coord = (isize, isize);

fn main() {
    let grid = parse_input();
    let aligned_count = part_one(&grid);
    let total_count = aligned_count + part_two(&grid);
    println!("{aligned_count}");
    println!("{total_count}");
}

fn parse_input() -> TreeGrid {
    let mut lines = INPUT_STR.lines();
    from_fn(|_| {
        let line = lines.next().unwrap();
        let bytes = line.trim().as_bytes();
        from_fn(|x| bytes[x] == b'#')
    })
}

fn part_one(grid: &TreeGrid) -> usize {
    coords_iter(0, 0)
        .map(|coord| count_aligned_squares(grid, coord))
        .sum()
}

/// Count the number of grid-aligned squares which share this top-left coord.
fn count_aligned_squares(grid: &TreeGrid, (x0, y0): Coord) -> usize {
    if !is_tree(grid, (x0, y0)) {
        return 0;
    }

    (x0 + 1..SIZE)
        .filter(|&x1| is_tree(grid, (x1, y0)))
        .filter(|&x1| {
            let y1 = y0 + (x1 - x0);
            is_tree(grid, (x0, y1)) && is_tree(grid, (x1, y1))
        })
        .count()
}

fn part_two(grid: &TreeGrid) -> usize {
    coords_iter(0, 0)
        .map(|coord| count_unaligned_squares(grid, coord))
        .sum()
}

/// Count the number of grid-aligned squares which share this leftmost coord.
fn count_unaligned_squares(grid: &TreeGrid, (x0, y0): Coord) -> usize {
    if !is_tree(grid, (x0, y0)) {
        return 0;
    }

    // Find all trees to the right and down from the coord.
    coords_iter(x0 + 1, y0 + 1)
        .filter(|&coord| is_tree(grid, coord))
        .filter(|&(x1, y1)| {
            // Check other two points, with an offset to the right and up.
            let x_offset = y1 - y0;
            let y_offset = x0 - x1;
            is_tree(grid, (x0 + x_offset, y0 + y_offset))
                && is_tree(grid, (x1 + x_offset, y1 + y_offset))
        })
        .count()
}

/// Creates an iterator covering all coords in a rectangle from `x_start..SIZE` and `y_start..SIZE`.
fn coords_iter(x_start: isize, y_start: isize) -> impl Iterator<Item = Coord> {
    (y_start..SIZE).flat_map(move |y| (x_start..SIZE).map(move |x| (x, y)))
}

fn is_tree(grid: &TreeGrid, (x, y): Coord) -> bool {
    grid.get(y as usize)
        .and_then(|row| row.get(x as usize))
        .copied()
        .unwrap_or(false)
}
