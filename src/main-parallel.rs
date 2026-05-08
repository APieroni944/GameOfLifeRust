use rayon::prelude::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Live,
    Dead,
}

// Flat 1D grid representation for easy slicing and parallel processing
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

fn init_grid(width: usize, height: usize) -> Grid {
    let mut cells = vec![Cell::Dead; width * height];
    
    let gy = 4; let gx = 2;
    let points = [
        (gy+4, gx+1), (gy+4, gx+2), (gy+5, gx+1), (gy+5, gx+2),
        (gy+4, gx+11), (gy+5, gx+11), (gy+6, gx+11),
        (gy+3, gx+12), (gy+7, gx+12),
        (gy+2, gx+13), (gy+2, gx+14), (gy+8, gx+13), (gy+8, gx+14),
        (gy+5, gx+15),
        (gy+3, gx+16), (gy+7, gx+16),
        (gy+4, gx+17), (gy+5, gx+17), (gy+6, gx+17),
        (gy+5, gx+18),
        (gy+2, gx+21), (gy+3, gx+21), (gy+4, gx+21),
        (gy+2, gx+22), (gy+3, gx+22), (gy+4, gx+22),
        (gy+1, gx+23), (gy+5, gx+23),
        (gy+0, gx+25), (gy+1, gx+25), (gy+5, gx+25), (gy+6, gx+25),
        (gy+2, gx+35), (gy+2, gx+36), (gy+3, gx+35), (gy+3, gx+36)
    ];

    for (y, x) in points {
        cells[y * width + x] = Cell::Live;
    }
    
    Grid { cells, width, height }
}

fn main() {
    let width = 50;
    let height = 30;
    let mut current = init_grid(width, height);
    let mut frame_count: u64 = 0;
    
    println!("Running parallel benchmark for exactly 10 seconds...");
    let start_time = Instant::now();
    let duration_limit = Duration::from_secs(10);

    while start_time.elapsed() < duration_limit {
        // Allocate a new flat buffer for the next frame
        let mut next_cells = vec![Cell::Dead; width * height];

        // Rayon Magic: Chunk the vector into individual row slices and process them in parallel
        next_cells
            .par_chunks_mut(width) // Converts rows into a parallel iterator
            .enumerate()           // Tracks the current row index (y)
            .skip(1)               // Skip the top dead border row
            .take(height - 2)      // Stop before the bottom dead border row
            .for_each(|(y, row)| {
                // Read from 'current.cells' immutably, write to 'row' concurrently
                for x in 1..(width - 1) {
                    let mut surround = 0;
                    
                    // Helper closure to quickly grab cells from the 1D shared state
                    let get_cell = |idx_y: usize, idx_x: usize| -> bool {
                        current.cells[idx_y * width + idx_x] == Cell::Live
                    };

                    if get_cell(y - 1, x - 1) { surround += 1; }
                    if get_cell(y - 1, x)     { surround += 1; }
                    if get_cell(y - 1, x + 1) { surround += 1; }
                    if get_cell(y,     x - 1) { surround += 1; }
                    if get_cell(y,     x + 1) { surround += 1; }
                    if get_cell(y + 1, x - 1) { surround += 1; }
                    if get_cell(y + 1, x)     { surround += 1; }
                    if get_cell(y + 1, x + 1) { surround += 1; }

                    row[x] = match current.cells[y * width + x] {
                        Cell::Live => match surround {
                            2 | 3 => Cell::Live,
                            _ => Cell::Dead,
                        },
                        Cell::Dead => match surround {
                            3 => Cell::Live,
                            _ => Cell::Dead,
                        },
                    };
                }
            });

        current.cells = next_cells;
        frame_count += 1;
    }

    let total_time = start_time.elapsed();
    println!("-------------------------------------------");
    println!("Total Frames Processed (Parallel): {}", frame_count);
    println!("Average Speed: {:.2} frames per second", frame_count as f64 / total_time.as_secs_f64());
}

