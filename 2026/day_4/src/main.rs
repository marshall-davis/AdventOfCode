use std::fs::File;
use std::io::{BufReader, BufRead};

fn main() {
    println!("Day 4 Part 1");
    let file: File = File::open("./input.txt").unwrap();
    let total: usize = BufReader::new(file)
        .lines()
        .map(|line| {
            let line = line.expect("Failed to read line.");
            // So what we want is to solve a "partial word" combinatoric problem.
            // Turns out, this is solving a mex (minimum excludant) problem.

            // First, we need the distances between pairs of conflicts.
            // This makes use of the enumeration to get the position and value of each character.
            let known: Vec<(usize, char)> = line.chars()
                .enumerate()
                .filter(|&(_, c)| c != '?')
                .collect();
            let mut distances:Vec<usize> = Vec::new();
            // This recurses through the Vector to calculate distances between conflicts.
            for (a, &(i, ci)) in known.iter().enumerate() {
                for &(j, cj) in &known[a + 1..] {
                    if ci != cj {
                        distances.push(j - i);
                    }
                }
            }
            // This is the specific form of the mex generic over an infinite set.
            // let mex = (0..).find(|n| !set.contains(n)).unwrap();
            let mex = (1..).find(|&p| distances.iter().all(|&d| d % p != 0)).unwrap();
            println!("Line: {}\tMex: {mex}", line);
            mex
        })
        .sum();

    println!("Total: {total}");
}

