mod game;
use crate::game::Game;
use crossterm::{
    ExecutableCommand,
    cursor::MoveTo,
    terminal::{Clear, ClearType},
};
use std::io::{self, Write}; // Required for stdout and the ExecutableCommand trait

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();

    // 1. Clear the entire screen
    stdout.execute(Clear(ClearType::All))?;
    // 2. Move the cursor to the top left (0, 0)
    stdout.execute(MoveTo(0, 0))?;

    // Ensure the commands are flushed to the terminal immediately
    stdout.flush()?;

    Ok(())
}

fn main() -> io::Result<()> {
    // let arr: [i8; 9] = [-1; 9];
    let mut game = Game::new();
    while !game.is_done() {
        clear_screen()?;
        println!("{}", game.display_board());
        game.handle();
    }
    return Ok(());
}
