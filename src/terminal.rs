use crate::PlayerState;

pub fn print_board(board: &[Option<PlayerState>; 9]) {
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