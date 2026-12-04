use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, BufReader, BufRead, Seek};

fn main() {
    // First we need the File so we can build a map.
    let file: File = File::open("./input.txt").unwrap();
    let rows = file_lines(&file).unwrap();
    let cols = get_longest_line(&file).unwrap().unwrap().len();
    let mut squares:usize = 0;
    println!("Building an {rows}x{cols} grid.");
    // OK, we're going flat today!
    let mut grid = Grid { field: vec!['.'; rows * cols], width: cols, height: rows };
    let mut landmarks: HashSet<Point> = HashSet::new();
    // I could probably use the iterator from .lines() directly rather than storing this
    // in a vector.
    BufReader::new(file)
        .lines()
        .enumerate()
        .for_each(|(row, line)| {
            match line {
                Ok(line) => {
                    line.chars().enumerate().for_each(|(col, char)| {
                        grid.field[row * cols + col] = char;
                        if char == '#' {
                            landmarks.insert(Point { y:row as isize, x:col as isize});
                        }
                    })
                },
                Err(err) => panic!("{}",err),
            }
        });
    for a in &landmarks {
        for b in &landmarks {
            let dx:isize = b.x - a.x;
            let dy:isize = b.y - a.y;

            if dx <= 0 || dy < 0 {
                continue;
            }

            let c = Point{x:b.x - dy, y:b.y + dx};
            let d = Point{x:a.x - dy, y:a.y + dx};

            if landmarks.contains(&d) && landmarks.contains(&c) {
                squares += 1;
            }
        }
    }
    // Scan all rows, moving top to bottom
    // for row in 0..grid.height {
    //     // Scan across left to right
    //     for col in 0..grid.width {
    //         let p = Point { x: col, y: row };
    //         println!("{:?}", p);
    //         squares += match grid_value(&p, &grid) {
    //             Some(value) => match value {
    //                 '#' => match find_squares(p, &grid) {
    //                     Ok(rectangles) => match rectangles {
    //                         Some(rectangles) => rectangles.len(),
    //                         None => {
    //                             0
    //                         }
    //                     },
    //                     Err(err) => panic!("{}", err)
    //                 },
    //                 _ => 0,
    //             },
    //             None => panic!("Left the grid!")
    //         };
    //     }
    // }

        // println!("Landmarks: {landmarks:?}");

        println!("Squares: {}", squares)
}

// fn find_squares(origin: Point, grid: &Grid) -> Result<Option<Vec<Rectangle>>, io::Error> {
//     let mut squares : Vec<Rectangle> = Vec::new();
//     // At this point we have to find other designators later in the row.
//     for column in origin.x+1..grid.width {
//         if let Some(i) = grid_value(&Point{y: origin.y, x: column}, &grid) && i == &'#' {
//             let candidate = Point { y: origin.y, x: column };
//             let height = candidate.x - origin.x;
//             if origin.x == 3usize {
//                 println!("DBG {origin:?}, {candidate:?}, {height}");
//             }
//             if let Some(m) = grid_value(&Point{y: origin.y + height, x: origin.x},&grid) &&
//                 let Some(n) = grid_value(&Point{y:origin.y + height, x: origin.x + height}, &grid) &&
//             m == &'#' && n == &'#'
//             {
//                 let rect = Rectangle(Point{..origin}, Point{y:origin.y + height, x: origin.x + height});
//                 squares.push(rect);
//             }
//         }
//     }
//
//     if squares.is_empty() {
//         println!("No square from {origin:?}");
//     }
//
//     Ok(Some(squares))
// }
//
// fn grid_value<'on>(at: &Point, on: &'on Grid) -> Option<&'on char> {
//     on.field.get(at.y * on.width + at.x)
// }

#[derive(Debug)]
struct Rectangle(Point, Point);

#[derive(Debug)]
struct Grid {
    field : Vec<char>,
    width : usize,
    height : usize,
}

#[derive(Hash, Eq, PartialEq, Debug)]
struct Point {
    x : isize, // column
    y : isize, // row
}

// Blatantly stolen from a Google search below this line.

fn file_lines(mut file: &File) -> io::Result<usize> {
    let mut buffer = [0; 16 * 1024]; // 16KB chunk buffer
    let mut count = 0;

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        count += buffer[..bytes_read].iter().filter(|&&b| b == b'\n').count();
    }

    file.seek(io::SeekFrom::Start(0))?;

    Ok(count + 1) // The files used here do NOT end in a new line
}

// This needs some work to handle the Option and multiple lines.
// I think I'd prefer it returned a tuple, (number, length, string)?
fn get_longest_line(mut file: &File) -> io::Result<Option<Vec<String>>> {
    let reader = BufReader::new(file);
    // .lines() handles streaming; max_by_key finds the maximum based on byte length
    let longest = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .into_iter()
        .max_by_key(|line| line.len()); // Swapping with .chars().count() checks character count

    file.seek(io::SeekFrom::Start(0))?;

    Ok(longest)
}

