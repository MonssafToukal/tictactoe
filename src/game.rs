use std::{
    fmt,
    io::{self},
};

const N_CELLS: usize = 9;

#[derive(Debug)]
pub enum GameState {
    Draw,
    P1Turn,
    P2Turn,
    Winner1,
    Winner2,
}

#[derive(Debug)]
enum Player {
    P1,
    P2,
}

impl Player {
    fn get_char(&self) -> char {
        match self {
            Player::P1 => 'X',
            Player::P2 => 'O',
        }
    }
    fn to_array() -> [Player; 2] {
        return [Player::P1, Player::P2];
    }
}

impl GameState {
    pub fn print(&self) -> () {
        match self {
            GameState::Draw => println!("It's a draw!"),
            GameState::P1Turn => println!("Player 1's turn"),
            GameState::P2Turn => println!("Player 2's turn"),
            GameState::Winner1 => println!("Player 1 is the winner!"),
            GameState::Winner2 => println!("Player 2 is the winner!"),
        }
    }
}

#[derive(Debug)]
pub struct Game {
    state: GameState,
    board: [char; N_CELLS],
}

impl Game {
    pub fn new() -> Game {
        return Game {
            state: GameState::P1Turn,
            board: [' '; N_CELLS],
        };
    }

    pub fn get_pos() -> Result<(i8, i8), String> {
        println!("please input the move: x,y");
        let mut move_pos = String::new();
        io::stdin()
            .read_line(&mut move_pos)
            .expect("failed to read input from player");
        let (x, y) = move_pos
            .trim()
            .split_once(',')
            .ok_or_else(|| "input must contain a comma (e.g '6,9')".to_string())?;
        let x: i8 = x
            .trim()
            .parse()
            .map_err(|_| format!("'{}' is not a valid position", x))?;
        let y: i8 = y
            .trim()
            .parse()
            .map_err(|_| format!("'{}' is not a valid position", y))?;

        if !(1..=3).contains(&x) || !(1..=3).contains(&y) {
            return Err(
                "one of the numbers provided is not between 1 and 3 inclusively".to_string(),
            );
        }

        return Ok((x, y));
    }

    pub fn print_state(&self) -> () {
        self.state.print();
    }

    pub fn get_board(&self) -> &[char] {
        return &self.board;
    }

    pub fn display_board(&self) -> BoardDisplay<'_> {
        BoardDisplay {
            board: self.get_board(),
        }
    }

    pub fn is_done(&self) -> bool {
        match self.state {
            GameState::Draw => return true,
            GameState::P1Turn => return false,
            GameState::P2Turn => return false,
            GameState::Winner1 => return true,
            GameState::Winner2 => return true,
        }
    }

    pub fn handle(&mut self) -> () {
        match self.state {
            GameState::Draw => return (),
            GameState::P1Turn => self.update_board(Player::P1),
            GameState::P2Turn => self.update_board(Player::P2),
            GameState::Winner1 => return (),
            GameState::Winner2 => return (),
        }
        // The board is full
        
    }

    fn update_board(&mut self, player: Player) {
        let (x, y) = match Self::get_pos() {
            Ok(t) => t,
            Err(e) => {
                println!("{}", e);
                return;
            }
        };
        let c = player.get_char();
        let index = ((y - 1) * 3 + (x - 1)) as usize;
        self.board[index] = c;
    }

    fn is_winner(&self) -> Result<Player, ()>{
       for p in Player::to_array() {
           if self.horizontal_match(&p) {
               return Ok(p)
           } else if self.vertical_match(p)  {
               return Ok(p)
           } else if self.diagonal_match(p) {
               return Ok(p)
           }
       } 
        return Err(());
    }

    fn horizontal_match(&self, p: Player) -> bool {
        for y in 1..=3 {
            let mut is_equal = true;
            for x in 1..=3 {
                let index = ((y - 1) * 3 + (x - 1)) as usize;
                if self.board[index] != p.get_char() {
                   is_equal = false;
                    break;
                }
            }
            if is_equal {
                return true
            }
        }
        return false
    }

    fn vertical_match(&self, p: Player) -> bool {
        for x in 1..=3 {
            let mut is_equal = true;
            for y in 1..=3 {
                let index = ((y - 1) * 3 + (x - 1)) as usize;
                if self.board[index] != p.get_char() {
                   is_equal = false;
                    break;
                }
            }
            if is_equal {
                return true
            }
        }
        return false
    }

    fn diagonal_match(&self, p: Player) -> bool {
        //left diagonal
        let right_diagonal = [self.board[2], self.board[4], self.board[6]];
        if self.left_diagonal_match(p) || self.right_diagonal_match(p) {
            return true
        }
        return false
    }

    fn right_diagonal_match(&self, p: Player) -> bool {
        let right_diagonal = [self.board[0], self.board[4], self.board[8]];
        for elem in right_diagonal {
           if elem != p.get_char() {
               return false
           }
        }
        return true
    }

    fn left_diagonal_match(&self, p: Player) -> bool {
        let left_diagonal = [self.board[0], self.board[4], self.board[8]];
        for elem in left_diagonal {
           if elem != p.get_char() {
               return false
           }
        }
        return true
    }

}

pub struct BoardDisplay<'a> {
    board: &'a [char],
}
impl fmt::Display for BoardDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = self.board;
        // print coordinates
        writeln!(f, "x: | 1 | 2 | 3 | ")?;
        writeln!(f, "---------------------")?;

        writeln!(f, "   | {} | {} | {} | y: 1", b[0], b[1], b[2])?;
        writeln!(f, "---------------------")?;
        writeln!(f, "   | {} | {} | {} | y: 2", b[3], b[4], b[5])?;
        writeln!(f, "---------------------")?;

        return write!(f, "   | {} | {} | {} | y: 3", b[6], b[7], b[8]);
    }
}
