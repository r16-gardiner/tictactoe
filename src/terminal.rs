use crate::PlayerState;
use std::io;

pub fn print_board(board: &[Option<PlayerState>; 9]) {
    for (row, chunk) in board.chunks(3).enumerate() {
        println!("   |   |   ");
        println!(
            " {} | {} | {} ",
            transform_cell(&chunk[0], row * 3 + 1),
            transform_cell(&chunk[1], row * 3 + 2),
            transform_cell(&chunk[2], row * 3 + 3)
        );
        if row < 2 {
            println!("___|___|___");
        } else {
            println!("   |   |   ");
        }
    }
}

fn transform_cell(cell: &Option<PlayerState>, position: usize) -> char {
    match cell {
        None => char::from_digit(position as u32, 10).unwrap(),
        Some(PlayerState::X) => 'X',
        Some(PlayerState::O) => 'O',
    }
}

#[derive(Debug)]
pub enum InputError {
    InvalidNumber,
    InvalidInput,
}

pub enum ParseInputError {
    Io(io::Error),
    Value(InputError),
    EndOfInput,
}

fn parse_input(input: &str) -> Result<usize, InputError> {
    input
        .trim()
        .parse::<usize>()
        .map_err(|_| InputError::InvalidNumber)
        .and_then(|input| {
            if (1..=9).contains(&input) {
                Ok(input - 1usize)
            } else {
                Err(InputError::InvalidInput)
            }
        })
}

pub fn get_user_input() -> Result<usize, ParseInputError> {
    let mut input = String::new();
    let bytes_read = io::stdin()
        .read_line(&mut input)
        .map_err(ParseInputError::Io)?;
    if bytes_read == 0 {
        return Err(ParseInputError::EndOfInput);
    }
    parse_input(&input).map_err(ParseInputError::Value)
}
