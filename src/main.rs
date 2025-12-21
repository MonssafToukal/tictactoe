mod game;
use crate::game::Game;
use std::time;
use std::{io::{self}, thread::sleep}; // Required for stdout and the ExecutableCommand trait

fn main() -> io::Result<()> {
    // let arr: [i8; 9] = [-1; 9];
    let mut game = Game::new();
    loop  {
        if let Err(e) = game.handle() {
            println!("error occured: {}", e);
            sleep(time::Duration::from_secs(5));
        }
    }
}
