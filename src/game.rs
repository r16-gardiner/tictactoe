use crate::PlayerState;

#[derive(PartialEq, Debug)]
pub enum PlacePieceError {
    OutOfBounds,
    Occupied
}

#[derive(PartialEq, Debug)]
pub enum TurnResult {
    Continue(PlayerState),
    Win(PlayerState),
    Draw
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
) -> Result<TurnResult, PlacePieceError> {
    place_piece(board, player, position)?;

    if has_won(board, player, position) {
        Ok(TurnResult::Win(player))
    } else if is_full(board) {
        Ok(TurnResult::Draw)
    } else {
        Ok(TurnResult::Continue(next_player(player)))
    }
}

fn has_won(
    board: &[Option<PlayerState>; 9], 
    player: PlayerState, 
    position: usize
) -> bool {

    let n = 3;
    let r = position / n;
    let c = position % n;


    let won_column = (0..n).all(|i| board[n * i + c] == Some(player));

    let won_row = (0..n).all(|i| board[n * r + i] == Some(player));

    let won_diag = r == c && (0..n).all(|i| board[n * i + i] == Some(player));
    let won_anti_diag = c == n - r - 1 && (0..n).all(|i| board[n * i + (n - 1 - i)] == Some(player));

    won_column || won_row || won_diag || won_anti_diag
}

fn is_full(board: &[Option<PlayerState>; 9]) -> bool {
    board.iter().all(|cell| cell.is_some())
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
    #[test]
    fn test_turn_continues_with_next_player() {
        let mut board: [Option<PlayerState>; 9] = [None; 9];
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, PlayerState::X, 3);
        assert_eq!(res, Ok(TurnResult::Continue(PlayerState::O)));
    }

    #[test]
    fn test_turn_wins_on_row() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::X), None, 
            Some(PlayerState::O), Some(PlayerState::O), None, 
            None, None, None
            ];
        let winner: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, winner, 2);
        assert_eq!(res, Ok(TurnResult::Win(winner)));
    }

    #[test]
    fn test_turn_wins_on_column() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::O), None, 
            Some(PlayerState::X), Some(PlayerState::O), None, 
            None, None, None
            ];
        let winner: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, winner, 6);
        assert_eq!(res, Ok(TurnResult::Win(winner)));
    }

    #[test]
    fn test_turn_wins_on_diagonal() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::O), None, 
            Some(PlayerState::O), Some(PlayerState::X), None, 
            None, None, None
            ];
        let winner: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, winner, 8);
        assert_eq!(res, Ok(TurnResult::Win(winner)));
    }

    #[test]
    fn test_turn_wins_on_anti_diagonal() {
        let mut board: [Option<PlayerState>; 9] = [
            None, Some(PlayerState::O), Some(PlayerState::X), 
            Some(PlayerState::O), Some(PlayerState::X), None, 
            None, None, None
            ];
        let winner: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, winner, 6);
        assert_eq!(res, Ok(TurnResult::Win(winner)));
    }

    #[test]
    fn test_turn_draws_on_full_board() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::X), Some(PlayerState::O), 
            Some(PlayerState::O), Some(PlayerState::O), Some(PlayerState::X), 
            None, Some(PlayerState::X), Some(PlayerState::O)
            ];
        let player: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, player, 6);

        assert_eq!(res, Ok(TurnResult::Draw));
    }

    #[test]
    fn test_win_takes_precedence_over_draw() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::O), Some(PlayerState::X), 
            Some(PlayerState::O), Some(PlayerState::X), Some(PlayerState::X), 
            None, Some(PlayerState::O), Some(PlayerState::O)
            ];
        let player: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, player, 6);

        assert_eq!(res, Ok(TurnResult::Win(player)));
    }

    #[test]
    fn test_turn_rejects_occupied_cell() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::X), Some(PlayerState::O), 
            Some(PlayerState::O), Some(PlayerState::O), Some(PlayerState::X), 
            None, Some(PlayerState::X), Some(PlayerState::O)
            ];
        let player: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, player, 1);

        assert_eq!(res, Err(PlacePieceError::Occupied));
    }

    #[test]
    fn test_turn_rejects_out_of_bounds_position() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::X), Some(PlayerState::O), 
            Some(PlayerState::O), Some(PlayerState::O), Some(PlayerState::X), 
            None, Some(PlayerState::X), Some(PlayerState::O)
            ];
        let player: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, player, 10);

        assert_eq!(res, Err(PlacePieceError::OutOfBounds));
    }

    #[test]
    fn test_rejected_turn_preserves_board() {
        let mut board: [Option<PlayerState>; 9] = [
            Some(PlayerState::X), Some(PlayerState::X), Some(PlayerState::O), 
            Some(PlayerState::O), Some(PlayerState::O), Some(PlayerState::X), 
            None, Some(PlayerState::X), Some(PlayerState::O)
            ];
        let old_board: [Option<PlayerState>; 9] = board.clone();
        let player: PlayerState  = PlayerState::X;
        let res: Result<TurnResult, PlacePieceError> = player_turn(&mut board, player, 10);

        assert_eq!(res, Err(PlacePieceError::OutOfBounds));
        assert!(old_board == board );
    }
}
