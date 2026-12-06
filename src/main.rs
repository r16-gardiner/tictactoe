#[derive(Copy, Clone, PartialEq, Debug)]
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

#[derive(PartialEq, Debug)]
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

fn next_player(player: PlayerState) -> PlayerState {
    match player {
        PlayerState::X => PlayerState::O,
        PlayerState::O => PlayerState::X,
    }
}

fn player_turn(
    board: &mut [Option<PlayerState>; 9], 
    player: PlayerState, 
    position: usize
) -> Result<PlayerState, PlacePieceError> {
    place_piece(board, player, position)?;
    Ok(next_player(player))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_move() {
        let mut board: [Option<PlayerState>; 9] = [None; 9];
        let result = place_piece(&mut board, PlayerState::X, 0);
        assert!(result.is_ok());
        assert_eq!(board[0], Some(PlayerState::X));

    }

    #[test]
    fn test_occupied_cell() {
        let mut board: [Option<PlayerState>; 9] = [Some(PlayerState::O); 9];
        let result = place_piece(&mut board, PlayerState::X, 0);
        assert_eq!(result, Err(PlacePieceError::Occupied));
    }

    #[test]
    fn test_invalid_index() {
        let mut board: [Option<PlayerState>; 9] = [Some(PlayerState::O); 9];
        let result = place_piece(&mut board, PlayerState::X, 100);
        assert_eq!(result, Err(PlacePieceError::OutOfBounds));
    }
}