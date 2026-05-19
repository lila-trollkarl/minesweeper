// use rand;
use rand::RngExt;

fn main() {
    println!("Hello, world!");
    let b = Board::gen_new(30, 20, 20);
    b.display();
}

fn game_over() {}
fn win() {}

struct Board {
    width: usize,
    height: usize,
    mine_count: usize,
    squares: Vec<usize>,
    visible: Vec<bool>,
}

impl Board {
    fn display(&self) {
        for r in 0..self.height {
            for c in 0..self.width {
                if self.visible[r * self.width + c] {
                    print!("{}", self.squares[r * self.width + c]);
                } else {
                    print!(".")
                }
            }
            println!();
        }
    }

    fn reveal(&mut self, r: usize, c: usize) {
        self.visible[r * self.width + c] = true;
    }

    fn gen_new(width: usize, height: usize, mine_count: usize) -> Board {
        let mut squares = vec![0 as usize; width * height];
        let visible = vec![true; width * height];

        // place mines
        let mut rng = rand::rng();
        let mut count = 0;
        while count < mine_count {
            let x = rng.random_range(0..height * width) as usize;
            if squares[x] != 9 {
                squares[x] = 9;
                count += 1;
            }
        }

        // counts surrounding mines
        let offsets: [(i32, i32); 8] = [
            (0, -1),
            (0, 1),
            (1, -1),
            (-1, -1),
            (1, 1),
            (-1, 0),
            (1, 0),
            (-1, 1),
        ];
        for i in 0..squares.len() {
            if squares[i] == 9 {
                continue;
            }

            let mut count = 0;

            let row = i / width;
            let col = i % width;

            for (r, c) in offsets {
                let temp_r = row as i32 + r;
                let temp_c = col as i32 + c;

                if temp_r >= 0 && temp_r < height as i32 && temp_c >= 0 && temp_c < width as i32 {
                    if squares[temp_r as usize * width + temp_c as usize] == 9 {
                        count += 1;
                    }
                }
            }
            squares[i] = count;
        }
        Board {
            width,
            height,
            mine_count,
            squares,
            visible,
        }
    }
}
