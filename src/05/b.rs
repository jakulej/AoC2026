use std::{collections::HashSet, format};

#[derive(Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

pub fn resolve(input: &[u8]) -> String {
    let buttons: Vec<Button> = input
        .split(|b| b == &b' ')
        .map(|button| match_button(std::str::from_utf8(button).unwrap()))
        .collect();

    find_combinations(&buttons, std::usize::MAX, 9999)
    .iter().sum::<usize>()
    .to_string()
}

fn match_button(button: &str) -> Button {
    let button = button.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

    if button.len() == 1 {
        return Button::Append(button.parse::<usize>().unwrap());
    } else if button.starts_with("*") {
        return Button::Mult(button.chars().nth(1).unwrap() as usize - b'0' as usize);
    } else if button.starts_with("/") {
        return Button::Div(button.chars().nth(1).unwrap() as usize - b'0' as usize);
    } else if button.contains("->") {
        let first = button.chars().nth(0).unwrap() as usize - b'0' as usize;
        let second = button.chars().nth(3).unwrap() as usize - b'0' as usize;
        return Button::Replace(first, second);
    } else if button == "oct" {
        return Button::Oct;
    }
    Button::Bksp
}
fn click_button(button: &Button, display: usize) -> usize {
    match button {
        Button::Append(x) => display * 10 + x,
        Button::Div(x) => display / x,
        Button::Mult(x) => display * x,
        Button::Bksp => display / 10,
        Button::Oct => format!("{:o}", display).parse::<usize>().unwrap(),
        Button::Replace(x, y) => display
            .to_string()
            .replace(&x.to_string(), &y.to_string())
            .parse::<usize>()
            .unwrap(),
    }
}
fn find_combinations(button_list: &Vec<Button>, max_steps: usize, limit: usize) -> HashSet<usize> {
    let mut max_steps = max_steps;
    let (mut visited, mut new) = (HashSet::from([0usize]), Vec::from([0usize]));
    while !new.is_empty() && max_steps > 0{
        max_steps -= 1;
        let mut next = HashSet::new();
        for display_value in new {
            for button in button_list {
                let new_val = click_button(button, display_value);
                if new_val <= limit {
                    visited.insert(new_val).then(|| next.insert(new_val));
                }
            }
        }
        new = Vec::from(next.into_iter().collect::<Vec<usize>>());
    }

    visited
}
