use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell{
    Live,
    Dead,
}
impl Cell{
    fn Display(&self) {
        match self {
            Cell::Live => print!(" #"),
            Cell::Dead => print!(" ."),
        }
    }
}

fn PrintGrid(grid: &[[Cell; 50]; 30]) {
    //print!("\x1B[H");
    for x in 1..29 {
        for y in 1..49 {
            grid[x][y].Display();
        }
        println!();
    }
}

fn InitGrid() -> [[Cell; 50]; 30] {
    let mut grid = [[Cell::Dead; 50]; 30];
    
    // Offset slightly top-left so the gliders have room to fly across the screen
    let gy = 4; 
    let gx = 2;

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
        grid[y][x] = Cell::Live;
    }
    grid
}

fn main() {
    let mut current = InitGrid();
    let mut frameno :u32 = 1;
    let start_time = Instant::now();
    let duration_limit = Duration::from_secs(10);
    while start_time.elapsed() < duration_limit {
        let mut livecount :u32 = 0;
        let mut next = [[Cell::Dead; 50]; 30];
        for x in 1..29 {
            for y in 1..49 {
                //println!("{x}{y}");
                let mut surround = 0;
                if matches!(current[x-1][y-1], Cell::Live) {surround += 1;}
                if matches!(current[x][y-1], Cell::Live) {surround += 1;}
                if matches!(current[x+1][y-1], Cell::Live) {surround += 1;}
                if matches!(current[x-1][y], Cell::Live) {surround += 1;}
                if matches!(current[x+1][y], Cell::Live) {surround += 1;}
                if matches!(current[x-1][y+1], Cell::Live) {surround += 1;}
                if matches!(current[x][y+1], Cell::Live) {surround += 1;}
                if matches!(current[x+1][y+1], Cell::Live) {surround += 1;}
                //println!("{surround}");
                next[x][y] = match current[x][y] {
                    Cell::Live => {
                        match surround {
                            2 | 3 => {
                                //println!("stays alive");
                                livecount += 1;
                                Cell::Live
                            },
                            _ => {
                                //println!("Cell dies"); 
                                Cell::Dead
                            },
                        }
                    }
                    Cell::Dead => {
                        match surround{
                            3 => {
                                //println!("Cell born"); 
                                livecount += 1;
                                Cell::Live
                            },
                            _ => {
                                //println!("stays dead");
                                Cell::Dead
                            },
                        }
                    }
                }
            }
        }
        //if current == next {println!("No changes");}
        current = next;
        //println!("{livecount}");
        //println!("{frameno}");
        //println!("Printing grid");
        //PrintGrid(&current);
        frameno += 1;
        //std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let total_time = start_time.elapsed();
    println!("-------------------------------------------");
    println!("Total Frames Processed: {}", frameno);
    println!("Average Speed: {:.2} frames per second", frameno as f64 / total_time.as_secs_f64());
}
