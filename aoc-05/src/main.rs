use std::collections::HashSet;

const INPUT_STR: &'static str = include_str!("../input.txt");

fn main() {
    let buttons = parse_input();
    println!("{}", part_one(&buttons));
    println!("{}", part_two(&buttons));
}

fn part_one(buttons: &[Button]) -> u32 {
    let mut numbers = HashSet::new();

    apply_recursive(0, 3, buttons, Button::apply_to, &mut |val| {
        numbers.insert(val);
        true
    });

    numbers.iter().sum()
}

fn part_two(buttons: &[Button]) -> u32 {
    let mut numbers = HashSet::new();

    apply_recursive(
        0,
        usize::MAX,
        buttons,
        Button::apply_to_part_two,
        &mut |val| numbers.insert(val),
    );

    numbers.iter().sum()
}

fn parse_input() -> Vec<Button> {
    INPUT_STR
        .split_whitespace()
        .map(|button| {
            if button.len() == 3 {
                Button::Append(button[1..2].parse().unwrap())
            } else if &button[..2] == "[*" {
                Button::Multiply(button[2..3].parse().unwrap())
            } else if &button[..2] == "[/" {
                Button::Divide(button[2..3].parse().unwrap())
            } else if &button[2..4] == "->" {
                Button::Replace(button[1..2].parse().unwrap(), button[4..5].parse().unwrap())
            } else if button == "[oct]" {
                Button::Octal
            } else {
                Button::Backspace
            }
        })
        .collect()
}

#[derive(Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn apply_to(&self, val: u32) -> u32 {
        match self {
            Button::Append(a) => val * 10 + a,
            Button::Multiply(a) => val * a,
            Button::Divide(a) => val / a,
            Button::Replace(a, b) => val
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{val:o}").parse().unwrap(),
            Button::Backspace => val / 10,
        }
    }

    fn apply_to_part_two(&self, val: u32) -> u32 {
        let res = self.apply_to(val);
        if res < 10000 { res } else { val }
    }
}

/// Will recurse to `depth`, or until an iteration has `number` return false for all values.
fn apply_recursive<F>(
    current: u32,
    depth: usize,
    buttons: &[Button],
    apply_fn: fn(&Button, u32) -> u32,
    number: &mut F,
) where
    F: FnMut(u32) -> bool,
{
    if depth == 0 {
        return;
    }

    let mut should_continue = false;

    for button in buttons {
        let val = apply_fn(button, current);
        should_continue |= number(val);

        if should_continue {
            apply_recursive(val, depth - 1, buttons, apply_fn, number);
        }
    }
}
