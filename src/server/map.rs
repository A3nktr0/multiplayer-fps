use std::usize;

use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GameMapData {
    walls: Vec<(f32, f32)>,
    free_pos: Vec<(f32, f32)>,
    floor: (f32, f32),
    rows: usize,
    cols: usize,
}

impl GameMapData {
    pub fn get_free_positions(&self) -> Vec<(f32, f32)> {
        self.free_pos.clone()
        // self.walls.clone()
    }
}

// #[derive(Serialize, Deserialize, Debug)]
// pub struct MiniMapData {
//     walls: Vec<(f32, f32)>,
// }

pub fn generate_map() -> GameMapData {
    let maze_len = 18;
    let maze_center_x = maze_len as f32 / 2.0;
    let maze_center_y = maze_len as f32 / 2.0;
    let (free_pos, walls) = maze_builder();

    GameMapData {
        walls,
        free_pos,
        floor: (maze_center_x - 0.5, maze_center_y - 0.5),
        rows: maze_len,
        cols: maze_len,
    }
}

fn maze_builder() -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
    //Creating a maze of size 3x3 with its middle piece set empty.
    let mut rng = rand::thread_rng();
    let mut maze: Vec<Vec<bool>> = vec![vec![false; 3]; 3];
    maze[1][1] = true;

    while maze.len() < 17 {
        let skip_axle = rng.gen_range(1..=4);

        //Expending maze by duplicating first to the right and then to the bottom.
        maze.iter_mut()
            .for_each(|line| line.extend_from_within(1..));
        maze.extend_from_within(1..);

        let m_len = maze.len();
        let middle = (m_len) / 2;
        let position = (middle) / 2;

        //LEFT
        if skip_axle != 1 {
            let hole = 2 * (1 + (position as f32 * rng.gen::<f32>()) as usize);
            maze[middle][hole - 1] = true;
        }

        // //RIGHT
        if skip_axle != 2 {
            let hole = 2 * (1 + (position as f32 * rng.gen::<f32>()) as usize);
            maze[middle][m_len - hole] = true;
        }

        //TOP
        if skip_axle != 3 {
            let hole = 2 * (1 + (position as f32 * rng.gen::<f32>()) as usize);
            maze[hole - 1][middle] = true;
        }

        //BOTTOM
        if skip_axle != 4 {
            let hole = 2 * (1 + (position as f32 * rng.gen::<f32>()) as usize);
            maze[m_len - hole][middle] = true;
        }

        //For DEBUG, prints the maze.
        // for line in maze.iter() {
        //     for col in line {
        //         match col {
        //             true => print!("□"),
        //             false => print!("■"),
        //         }
        //     }
        //     println!("");
        // }
    }

    let mut free_pos: Vec<(f32, f32)> = Vec::new();
    let mut walls: Vec<(f32, f32)> = Vec::new();

    for (y, line) in maze.iter().enumerate() {
        for (x, elem) in line.iter().enumerate() {
            // if *elem == true {
            //     free_pos.push((x as f32, y as f32));
            // } else {
            //     walls.push((x as f32, y as f32));
            // }
            match elem {
                false => walls.push((x as f32, y as f32)),
                true => free_pos.push((x as f32, y as f32)),
            }
        }
    }

    (free_pos, walls)
}
