mod game;
mod terminal;


#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PlayerState {
    X,
    O
}

fn main() {
    let mut board: [Option<PlayerState>; 9] = [Some(PlayerState::X); 9];

    let mut current_player = PlayerState::X;
    terminal::print_board(&board);

}


