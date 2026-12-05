use std::collections::HashSet;
use std::fs::File;
use std::io::{BufReader, BufRead};

fn main() {
    let file: File = File::open("./input.txt").expect("file not found.");
    let mut buttons: Vec<String> = Vec::new();
    let mut options:HashSet<String> = HashSet::from(["0".to_string()]);
    BufReader::new(file)
        .lines()
        .for_each(|line| {
            let Ok(line) = line else {panic!("Could not read line.")};
            buttons.extend(line.split_whitespace().map(|s| s.trim_matches(['[',']']).to_string()));
        });

    println!("Buttons: {:?}", buttons);

    loop {
        let count = options.len();
        let next: Vec<String> = options.iter()
            .flat_map(|o| buttons.iter().map(move |b| push(b, o.clone())))
            .filter(|r| r.len() <= 4)
            .collect();
        options.extend(next);

        if count == options.len() {break}
    }

    // buttons.iter().for_each(|b1| {
    //     let r1 = push(&b1, initial.clone());
    //     options.insert(r1.clone());
    //     buttons.iter().for_each(|b2| {
    //         let r2 = push(&b2, r1.clone());
    //         options.insert(r2.clone());
    //         buttons.iter().for_each(|b3| {
    //             let r3 = push(&b3, r2.clone());
    //             options.insert(r3.clone());
    //         })
    //     })
    // });

    println!("Sum: {:?}",
             &options.iter().map(|option: &String| -> usize {option.parse().expect("Bad option")}).sum::<usize>()
    );
}

fn push(button: &str, mut prev:String) -> String {
    if button == "bksp" {
        if prev.len() == 1 {
            return "0".to_string();
        }
        prev.pop();
        return prev
    }
    if button == "oct" {
        return format!("{:o}", prev.parse::<usize>().unwrap())
    }
    if button.starts_with('/') {
        let operand = button.chars().skip(1).collect::<String>();
        let result = prev.parse::<usize>().unwrap() / operand.parse::<usize>().expect("Did not parse operand.");
        return result.to_string();
    }
    if button.starts_with('*') {
        let factor = button.chars().skip(1).collect::<String>();
        return (prev.parse::<usize>().unwrap() * factor.parse::<usize>().expect("Did not parse operand.")).to_string();
    }
    if button.contains("->") {
        let search = &button.chars().nth(0).expect("Didn't slice").to_string();
        let replace = &button.chars().nth(3).expect("Didn't slice").to_string();
        return prev.replace(search, replace);
    }

    if prev == "0" {
        return button.to_string();
    } else {
         prev.push_str(button);
        prev
    }
}