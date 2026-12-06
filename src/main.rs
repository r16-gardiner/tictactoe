#[derive(Copy, Clone)]
enum PlayerState {
    X,
    O
}

fn main() {
    let mut board: [Option<PlayerState>; 9] = [Some(PlayerState::X); 9];

    let mut current_player = PlayerState::X;
    print_board(&board);

}

fn print_board(board: &[Option<PlayerState>; 9]) {
    for (row, chunk) in board.chunks(3).enumerate() {
        println!("   |   |   ");
        println!(
            " {} | {} | {} ",
            transform_cell(&chunk[0]),
            transform_cell(&chunk[1]),
            transform_cell(&chunk[2])
        );
        if row < 2 {
            println!("___|___|___");
        } else {
            println!("   |   |   ");
        }
    }
}

fn transform_cell(cell: &Option<PlayerState>) -> char {
    match cell{
        None => ' ',
        Some(PlayerState::X) => 'X',
        Some(PlayerState::O) => 'O',
    }
}

enum PlacePieceError {
    OutOfBounds,
    Occupied
}

fn place_piece(board: &mut [Option<PlayerState>; 9], player: PlayerState, position: usize) 
    -> Result<(), PlacePieceError> {
        let choice: Option<&mut Option<PlayerState>> = board.get_mut(position);
        match choice {
            Some(value) if value.is_none() => {
                *value = Some(player); 
                Ok(())
            },
            Some(_) => Err(PlacePieceError::Occupied),
            None => Err(PlacePieceError::OutOfBounds),
        }

}