mod game;
mod terminal;
use std::io;
use terminal::{ParseInputError, InputError};
use game::{PlacePieceError, TurnResult, player_turn};


#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PlayerState {
    X,
    O
}

fn main() -> Result<(), io::Error>{

    let mut board: [Option<PlayerState>; 9] = [None; 9];

    let mut current_player = PlayerState::X;

    loop {
        terminal::print_board(&board);
        let input = terminal::get_user_input();
        let position = match input {
            Ok(value) => value,
            Err(ParseInputError::Value(InputError::InvalidInput)) => {
                println!("Invalid input. Please enter a number between 1 and 9.");
                continue;
            }
            Err(ParseInputError::Value(InputError::InvalidNumber)) => {
                println!("Invalid number. Please enter a number between 1 and 9.");
                continue;
            }
            Err(ParseInputError::EndOfInput) => break,
            Err(ParseInputError::Io(error)) => return Err(error),
        };
        let result: Result<TurnResult, PlacePieceError> = player_turn(&mut board, current_player, position);
        match result {
            Ok(TurnResult::Continue(player)) => {
                current_player = player
            }
            Ok(TurnResult::Win(_)) => {
                terminal::print_board(&board);
                println!("You Won!");
                break;
            }
            Ok(TurnResult::Draw) => {
                terminal::print_board(&board);
                println!("You drew, better luck next time!");
                break;
            }
            Err(PlacePieceError::Occupied) => {
                println!("Cell already occupied. Please choose another cell.");
                continue;
            }
            Err(PlacePieceError::OutOfBounds) => {
                println!("Invalid input. Please enter a number between 1 and 9.");
                continue;
            }
        };

    }
    Ok(())
}


