mod game;
mod terminal;
use std::io;
use terminal::ParseInputError;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PlayerState {
    X,
    O
}

fn main() -> Result<(), io::Error>{

    let mut board: [Option<PlayerState>; 9] = [Some(PlayerState::X); 9];

    let mut current_player = PlayerState::X;
    terminal::print_board(&board);

    let input: Result<usize, ParseInputError> = terminal::get_user_input();

    Ok(())
}


