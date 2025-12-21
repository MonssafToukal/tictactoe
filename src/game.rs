use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::terminal::{Clear, ClearType};
use std::time::Duration;
use std::{fmt, thread};
use std::io;
use std::io::Write;

const N_CELLS: usize = 9;

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();

    // 1. Clear the entire screen
    stdout.execute(Clear(ClearType::All))?;
    // 2. Move the cursor to the top left (0, 0)
    stdout.execute(MoveTo(0, 0))?;
    // Ensure the commands are flushed to the terminal immediately
    stdout.flush()?;
    return Ok(());
}

#[derive(Debug)]
pub enum GameState {
    OnGoing,
    Draw,
    Win,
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
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Player::P1 => write!(f, "Player 1"),
            Player::P2 => write!(f, "Player 2"),
        }
    }
}

// impl GameState {
// }

#[derive(Debug)]
pub struct Game {
    state: GameState,
    board: [char; N_CELLS],
    current_player: Player,
}

impl Game {
    pub fn new() -> Game {
        return Game {
            state: GameState::OnGoing,
            board: [' '; N_CELLS],
            current_player: Player::P1,
        };
    }
    pub fn print(&self) -> () {
        clear_screen().unwrap();
        println!("{}", self.display_board());
    }

    pub fn get_pos() -> Result<(i8, i8), String> {
        println!("please input the move: y,x");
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

    pub fn get_board(&self) -> &[char] {
        return &self.board;
    }

    pub fn display_board(&self) -> BoardDisplay<'_> {
        BoardDisplay {
            board: self.get_board(),
        }
    }

    // pub fn is_done(&self) -> bool {
    //     match self.state {
    //         GameState::OnGoing => false,
    //         GameState::Draw => true,
    //         GameState::Win => true,
    //     }
    // }

    pub fn handle(&mut self) -> Result<(),String> {
        match self.state {
            GameState::OnGoing => self.handle_ongoing()?,
            GameState::Draw => self.handle_draw(),
            GameState::Win => self.handle_win(),
        }
        if self.is_winner() {
            self.state = GameState::Win;
        } else if !self.board.contains(&' ') {
            self.state = GameState::Draw;
        } else {
            match self.current_player {
                Player::P1 => self.current_player = Player::P2,
                Player::P2 => self.current_player = Player::P1,
            }
        }
        return Ok(());
    }

    fn update_board(&mut self) -> Result<(),String> {
        let (y, x) = Self::get_pos()?;
        let c = self.current_player.get_char();
        let index = ((y - 1) * 3 + (x - 1)) as usize;
        if self.board[index] != ' ' {
           return Err("the other player already played here. Try Again".to_string());
        }
        self.board[index] = c;
        return Ok(());
    }

    fn is_winner(&self) -> bool {
        if self.horizontal_match() {
            return true;
        } else if self.vertical_match() {
            return true;
        } else if self.diagonal_match() {
            return true;
        }
        return false;
    }

    fn horizontal_match(&self) -> bool {
        let arr = self.get_board();
        let rows = [[arr[0],arr[1],arr[2]], [arr[3],arr[4],arr[5]], [arr[6],arr[7],arr[8]]];

        return rows.iter().any(|r| r.iter().all(|c| c == &self.current_player.get_char()));
    }

    fn vertical_match(&self) -> bool {
        let arr = self.get_board();
        let rows = [[arr[0],arr[3],arr[6]], [arr[1],arr[4],arr[7]], [arr[2],arr[5],arr[8]]];

        return rows.iter().any(|r| r.iter().all(|c| c == &self.current_player.get_char()));
    }

    fn diagonal_match(&self) -> bool {
        if self.left_diagonal_match() || self.right_diagonal_match() {
            return true;
        }
        return false;
    }

    fn right_diagonal_match(&self) -> bool {
        let arr = self.get_board();
        let right_diagonal = [arr[0], arr[4], arr[8]];
        return right_diagonal.iter().all(|c| c == &self.current_player.get_char());
    }

    fn left_diagonal_match(&self) -> bool {
        let left_diagonal = [self.board[2], self.board[4], self.board[6]];
        return left_diagonal.iter().all(|c| c == &self.current_player.get_char());
    }

    fn handle_win(&self) {
        clear_screen().unwrap();
        println!("Congratulations! {} wins!", self.current_player);
        thread::sleep(Duration::from_millis(300));
    }

    fn handle_draw(&self) {
        clear_screen().unwrap();
        println!("It's a draw! Better luck next time!");
        thread::sleep(Duration::from_millis(300));
    }

    fn handle_ongoing(&mut self) -> Result<(), String> {
        self.print();
        self.update_board()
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
