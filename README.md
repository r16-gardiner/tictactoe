# Tic-tac-toe

A public log of learning Rust, starting with a command-line tic-tac-toe game.

## Where this is

The board is a fixed array of nine cells. Each cell is an `Option<PlayerState>`: `X`, `O`, or empty. Printing walks that array in rows of three. Placing a piece returns a `Result` — the index is out of bounds, or the cell is already taken.

`main` still fills every cell with `X` and prints the board. A turn loop and win checks come next.
