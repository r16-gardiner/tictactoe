use crate::PlayerState;

#[derive(PartialEq, Debug)]
pub enum PlacePieceError {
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

pub fn player_turn(
    board: &mut [Option<PlayerState>; 9], 
    player: PlayerState, 
    position: usize
) -> Result<PlayerState, PlacePieceError> {
    place_piece(board, player, position)?;
    Ok(next_player(player))
}


fn has_won(
    board: &[Option<PlayerState>; 9], 
    player: PlayerState, 
    position: usize
) -> bool {

    let n = 3;
    let r = position / n;
    let c = position % n;


    let col = (0..n).all(|i| board[n * i + c] == Some(player));

    let row = (0..n).all(|i| board[n * r + i] == Some(player));

    let diag = r == c && (0..n).all(|i| board[n * i + i] == Some(player));
    let anti_diag = c == n - r - 1 && (0..n).all(|i| board[n * i + (n - 1 - i)] == Some(player));

    col || row || diag || anti_diag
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
