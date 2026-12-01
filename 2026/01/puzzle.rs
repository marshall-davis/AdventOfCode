use std::fs::File;
use std::io::{self, BufRead};
use std::collections::HashMap;

fn main() ->io::Result<()>{
    let file = File::open("input.txt")?;
    let reader = io::BufReader::new(file);

    let mut counts = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&String, &i32)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(a.1));
    let top: Vec<&String> = counts_vec.iter().take(3).map(|(&ref c, _)| c).collect();
    let i: Vec<i32> = top.iter().map(|s| s.parse().unwrap()).collect();
    println!("{:?}", i);
    println!("{}", i.iter().product::<i32>());

    Ok(())
}