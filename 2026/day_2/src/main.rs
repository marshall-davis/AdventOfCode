use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

const WAYPOINTS: [char; 6]= ['r','o','y','g','b','v'];

fn main() {
    let mut position = 'r';
    let _map: HashMap<char, usize> = WAYPOINTS
        .into_iter()
        .enumerate()
        .map(|(i, x)| (x, i+1))
        .collect();
    let mut travelled = 0;

    // I don't understand why this works.
    if let Ok(lines) = instructions("./input.txt") {
        for line in lines.map_while(Result::ok) {
            for byte in line.bytes() {
                let steps = distance(position, char::from(byte));
                travelled += steps;
                position = byte as char;
            }
            println!("Line: {:?}\nDistance: {:?}\n", line, travelled);
            position = 'r';
            travelled = 0;
        }
    }
}

// I don't fully understand P as a type, or the complex type returned.
fn instructions<P>(path: P) -> io::Result<io::Lines<io::BufReader<File>>> where P: AsRef<Path> + std::fmt::Debug, {
    let file = File::open(&path);
    match file {
        Ok(file) => Ok(io::BufReader::new(file).lines()),
        Err(err) => {
            println!("{}, {:?}",err, path);
            std::process::exit(1);
        },
    }
}

fn distance(position: char, target: char) -> isize {
    let p = WAYPOINTS.iter().position(|&x| x == position).unwrap();
    let t = WAYPOINTS.iter().position(|&x| x == target).unwrap();
    let delta = t as isize - p as isize;

    let steps = match delta.cmp(&0) {
        std::cmp::Ordering::Greater => delta.abs(),
        std::cmp::Ordering::Less => WAYPOINTS.len() as isize + delta,
        std::cmp::Ordering::Equal => WAYPOINTS.len() as isize,
    }.abs();
    println!("Position {}:{}, Target {}:{}, Delta {}, Steps {}", position, p, target,t, delta, steps);
    steps
}