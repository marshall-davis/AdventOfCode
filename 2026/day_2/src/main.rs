use std::cmp::Ordering::Greater;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut position: char = 'r';
    let _map: HashMap<char, usize> = WAYPOINTS
        .into_iter()
        .enumerate()
        .map(|(i, x)| (x, i + 1))
        .collect();
    let mut travelled = 0;

    // if let is a special syntax
    if let Ok(lines) = instructions("./input.txt") {
        for line in lines.map_while(Result::ok) {
            // Get a hash map of letter occurrences. Then move the furthest.
            let mut counts = HashMap::new();
            for c in line.chars() {
                *counts.entry(c).or_insert(0) += 1;
            }
            println!("{:?}", counts);

            'counting: loop {
                // Fist, do we have any at this position?
                if counts.get(&position).is_some() {

                    let loop_distance = WAYPOINTS.len() * counts.get(&position).unwrap();
                    println!("{} is doing {} full loops, {} steps", position, counts.get(&position).unwrap(), loop_distance);
                    travelled += loop_distance;
                }

                let mut candidate = position;
                loop {
                    // That completes any full loops. Where do we go next?
                    let next = match candidate {
                        'r' => 'v',
                        'o' => break 'counting,
                        _ => WAYPOINTS[WAYPOINTS.iter().position(|&x| x == candidate).unwrap() - 1],
                    };

                    if counts.get(&next).is_some() && counts.get(&next).unwrap().cmp(&0) == Greater {
                        let movement= distance(position, next) as usize;
                        println!("Moved from {} to {}, {} steps.", position, next, movement);
                        *counts.entry(next).or_insert(1) -= 1;
                        travelled += movement;
                        position = next;
                        break
                    };

                    println!("Nothing to do with {}", next);
                    candidate = next;
                }
            }

            println!("Total: {}", travelled);
            travelled = 0;
            position = 'r';
        }
    }
}

// I don't fully understand P as a type, or the complex type returned. Is this a generic?
fn instructions<P>(path: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path> + std::fmt::Debug,
{
    let file = File::open(&path);
    match file {
        Ok(file) => Ok(io::BufReader::new(file).lines()),
        Err(err) => {
            println!("{}, {:?}", err, path);
            std::process::exit(1);
        }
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
    }
    .abs();
    // println!("Position {}:{}, Target {}:{}, Delta {}, Steps {}", position, p, target,t, delta, steps);
    steps
}
