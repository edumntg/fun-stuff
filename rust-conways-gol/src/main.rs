use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode},
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
        ExecutableCommand,
    },
    layout::Rect,
    style::{Color, Style},
    Terminal,
    widgets::Widget,
    Frame,
};
use std::io::{self, stdout};
use std::time::Duration;

const MATRIX_SIZE: usize = 100;

type Matrix = [[i8; MATRIX_SIZE]; MATRIX_SIZE]; // 2d array

struct MatrixWidget {
    matrix: Matrix,
}

impl Widget for MatrixWidget {
    fn render(self, area: Rect, buf: &mut ratatui::buffer::Buffer) {
        // Half-block trick: each terminal row holds 2 grid rows (top=▀ fg, bottom=bg)
        // This halves the terminal rows needed, doubling vertical grid capacity
        let grid_width = (MATRIX_SIZE * 2) as u16;
        let grid_height = (MATRIX_SIZE / 2) as u16;

        let start_x = area.x + (area.width.saturating_sub(grid_width) / 2);
        let start_y = area.y + (area.height.saturating_sub(grid_height) / 2);

        for pair_y in 0..(MATRIX_SIZE / 2) {
            let top_row    = &self.matrix[pair_y * 2];
            let bottom_row = &self.matrix[pair_y * 2 + 1];

            for x in 0..MATRIX_SIZE {
                let cell_x = start_x + (x * 2) as u16;
                let cell_y = start_y + pair_y as u16;

                if cell_x + 1 >= area.right() || cell_y >= area.bottom() {
                    continue;
                }

                let top_alive    = top_row[x] == 1;
                let bottom_alive = bottom_row[x] == 1;

                let (symbol, fg, bg) = match (top_alive, bottom_alive) {
                    (true,  true)  => ("█", Color::Black, Color::Black),
                    (true,  false) => ("▀", Color::Black, Color::White),
                    (false, true)  => ("▄", Color::Black, Color::White),
                    (false, false) => (" ", Color::White, Color::White),
                };

                for dx in 0..2u16 {
                    if let Some(cell) = buf.cell_mut((cell_x + dx, cell_y)) {
                        cell.set_symbol(symbol);
                        cell.set_style(Style::default().fg(fg).bg(bg));
                    }
                }
            }
        }
    }
}

fn initial_conditions() -> Matrix {
    // Create an empty matrix filled with random values from 0 to 1
    let mut matrix: Matrix = [[0; MATRIX_SIZE]; MATRIX_SIZE];
    for row in matrix.iter_mut() {
        for val in row.iter_mut() {
            let chance = rand::random::<f32>();
            if chance >= 0.7 {
                *val = 1i8;
            }
        }
    }
    matrix
}

fn get_alive_neighbors(matrix: Matrix, x: i8, y: i8) -> i8 {
    let mut num_alive: i8 = 0;

    for delta_x in -1..2i8 {
        for delta_y in -1..2i8 {
            if delta_x == 0 && delta_y == 0 { continue; }
            let pos_x: i8 = x + delta_x;
            let pos_y: i8 = y + delta_y;
            if pos_x < 0 || pos_x >= MATRIX_SIZE as i8 || pos_y < 0 || pos_y >= MATRIX_SIZE as i8 {
                continue;
            }

            let cell_state: i8 = matrix[pos_y as usize][pos_x as usize];
            if cell_state == 1 {
                num_alive += 1;
            }
        }
    }
    num_alive
}

fn conway_step(matrix: &mut Matrix) {
    let current = *matrix;
    for y in 0..MATRIX_SIZE {
        for x in 0..MATRIX_SIZE {
            let value = current[y][x];
            let neighbors: i8 = get_alive_neighbors(current, x as i8, y as i8);

            // The following conditions were taken from: https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life
            if value == 1 && neighbors < 2 {
                // Any live cell with fewer than two live neighbours dies, as if by underpopulation.
                matrix[y][x] = 0;
            } else if value == 1 && neighbors > 3 {
                // Any live cell with more than three live neighbours dies, as if by overpopulation.
                matrix[y][x] = 0;
            } else if value == 0 && neighbors == 3 {
                // Any dead cell with exactly three live neighbours becomes a live cell, as if by reproduction.
                matrix[y][x] = 1;
            }
        }
    }
}

fn main() -> io::Result<()> {

    // Create an empty matrix filled with random values from 0 to 1
    let mut matrix: Matrix = initial_conditions();

    // Setup terminal
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    loop {
        // Do conway step
        conway_step(&mut matrix);

        terminal.draw(|frame: &mut Frame| {
            let area = frame.area();

            // Bordered container
            let block = ratatui::widgets::Block::bordered().title("Matrix Renderer");
            let inner = block.inner(area);
            frame.render_widget(block, area);

            let widget = MatrixWidget { matrix };
            frame.render_widget(widget, inner);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    break;
                }
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
