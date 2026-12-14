use eframe::egui;
use std::fs;

fn main() -> eframe::Result<()>
{
    let options: eframe::NativeOptions = eframe::NativeOptions::default();

    eframe::run_native("Snake", options, Box::new(|_cc| Ok(Box::new(SnakeB::default()))))
}

#[derive(Clone, Copy)]
enum Direction
{
    Up,
    Down,
    Left,
    Right,
}

fn is_opposite(candidate: Direction, last: Direction) -> bool
{
    let result: bool = match (candidate, last)
    {
        (Direction::Up, Direction::Down) => true,
        (Direction::Down, Direction::Up) => true,
        (Direction::Left, Direction::Right) => true,
        (Direction::Right, Direction::Left) => true,
        _ => false,
    };
    return result;
}

fn direction(d: Direction) -> (f32, f32)
{
    let dir: (f32, f32) = match d
    {
        Direction::Up => (0.0, -1.0),
        Direction::Down => (0.0, 1.0),
        Direction::Left => (-1.0, 0.0),
        Direction::Right => (1.0, 0.0),
    };
    return dir;
}

struct SnakeB
{
    body: Vec<(f32, f32)>,
    fruit: (f32, f32),
    obstacles: Vec<(f32, f32)>,
    obstacle_count: usize,
    dir: Direction,
    last_dir: Direction,
    paused: bool,
    score: usize,
    high_score: usize,
    speed: f32,
    grid_x: usize,
    grid_y: usize,
    time_between_move: f64,
    next_step: f64,
}

impl SnakeB
{
    fn handle_input(&mut self, ui: &mut egui::Ui)
    {
        ui.input(|i|
        {
            if i.key_pressed(egui::Key::Escape)
            {
                self.paused = !self.paused;
                self.next_step = i.time + self.time_between_move;
            }
            if i.key_pressed(egui::Key::ArrowRight)
            {
                if !is_opposite(Direction::Right, self.last_dir)
                {
                    self.dir = Direction::Right;
                }
            }
            if i.key_pressed(egui::Key::ArrowLeft)
            {
                if !is_opposite(Direction::Left, self.last_dir)
                {
                    self.dir = Direction::Left;
                }
            }
            if i.key_pressed(egui::Key::ArrowDown)
            {
                if !is_opposite(Direction::Down, self.last_dir)
                {
                    self.dir = Direction::Down;
                }
            }
            if i.key_pressed(egui::Key::ArrowUp)
            {
                if !is_opposite(Direction::Up, self.last_dir)
                {
                    self.dir = Direction::Up;
                }
            }
        });
    }

    fn spawn_obstacles(&mut self)
    {
        self.obstacles.clear();

        let cols: usize = self.grid_x.max(1);
        let rows: usize = self.grid_y.max(1);
        let max_attempts: usize = cols * rows * 4;
        let mut attempts: usize = 0;

        while self.obstacles.len() < self.obstacle_count && attempts < max_attempts
        {
            attempts += 1;

            let rand_col: usize = rand::random_range(0..cols);
            let rand_row: usize = rand::random_range(0..rows);
            let ox: f32 = rand_col as f32 * self.speed;
            let oy: f32 = rand_row as f32 * self.speed;
            let obstacle: (f32, f32) = (ox, oy);

            let mut blocked: bool = false;

            if obstacle == self.fruit
            {
                blocked = true;
            }

            if !blocked
            {
                for &(sx, sy) in &self.body
                {
                    if (sx, sy) == obstacle
                    {
                        blocked = true;
                        break;
                    }
                }
            }

            if !blocked
            {
                for &(bx, by) in &self.obstacles
                {
                    if (bx, by) == obstacle
                    {
                        blocked = true;
                        break;
                    }
                }
            }

            if !blocked
            {
                self.obstacles.push(obstacle);
            }
        }
    }

    fn save_score(&mut self)
    {
        if self.score > self.high_score
        {
            self.high_score = self.score;
        }

        let mut past_entries: Vec<String> = Vec::new();
        let existing_result: Result<String, std::io::Error> = fs::read_to_string("scores.txt");
        if let Ok(contents) = existing_result
        {
            let mut line_index: usize = 0;
            for line in contents.lines()
            {
                let trimmed: &str = line.trim();
                if line_index == 0 && trimmed.starts_with("High Score:")
                {
                    let rest: &str = trimmed.trim_start_matches("High Score:").trim();
                    if let Ok(parsed_high) = rest.parse::<usize>()
                    {
                        if parsed_high > self.high_score
                        {
                            self.high_score = parsed_high;
                        }
                    }
                }
                else if !trimmed.is_empty()
                {
                    past_entries.push(trimmed.to_string());
                }
                line_index += 1;
            }
        }

        let mut output: String = String::new();
        let header: String = format!("High Score: {}\n", self.high_score);
        output.push_str(&header);

        let latest_line: String = format!("Score: {}\n", self.score);
        output.push_str(&latest_line);

        for entry in past_entries
        {
            output.push_str(&entry);
            output.push('\n');
        }

        let _write_res: Result<(), std::io::Error> = fs::write("scores.txt", output);
    }
}

impl Default for SnakeB
{
    fn default() -> Self
    {
        let mut game: Self = Self
        {
            body: vec![(90.0, 90.0), (60.0, 90.0), (30.0, 90.0)],
            fruit: (240.0, 90.0),
            obstacles: Vec::new(),
            obstacle_count: 12,
            dir: Direction::Right,
            last_dir: Direction::Right,
            paused: false,
            score: 0,
            high_score: 0,
            speed: 30.0,
            grid_x: 20,
            grid_y: 20,
            time_between_move: 0.3,
            next_step: 0.0,
        };
        game.spawn_obstacles();
        return game;
    }
}

impl eframe::App for SnakeB
{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame)
    {
        let now: f64 = ui.input(|i| i.time);

        self.handle_input(ui);

        if !self.paused && now >= self.next_step
        {
            self.next_step = now + self.time_between_move;
            if let Some(&(hx, hy)) = self.body.first()
            {
                let (dx, dy): (f32, f32) = direction(self.dir);
                let next_head: (f32, f32) = (hx + dx * self.speed, hy + dy * self.speed);
                let max_x: f32 = self.grid_x as f32 * self.speed;
                let max_y: f32 = self.grid_y as f32 * self.speed;
                let out_of_bounds: bool =
                    next_head.0 < 0.0
                    || next_head.1 < 0.0
                    || next_head.0 + self.speed > max_x
                    || next_head.1 + self.speed > max_y;

                let mut hit_self: bool = false;
                for &(sx, sy) in &self.body
                {
                    if (sx, sy) == next_head
                    {
                        hit_self = true;
                        break;
                    }
                }

                let mut hit_obstacle: bool = false;
                for &(ox, oy) in &self.obstacles
                {
                    if (ox, oy) == next_head
                    {
                        hit_obstacle = true;
                        break;
                    }
                }

                if out_of_bounds || hit_self || hit_obstacle
                {
                    self.save_score();
                    *self = Self::default();
                }
                else
                {
                    let ate_fruit: bool = next_head == self.fruit;

                    self.body.insert(0, next_head);
                    self.last_dir = self.dir;

                    if ate_fruit
                    {
                        self.score += 1;

                        let cols: usize = self.grid_x.max(1);
                        let rows: usize = self.grid_y.max(1);
                        let rand_col: usize = rand::random_range(0..cols);
                        let rand_row: usize = rand::random_range(0..rows);
                        let fx: f32 = rand_col as f32 * self.speed;
                        let fy: f32 = rand_row as f32 * self.speed;
                        self.fruit = (fx, fy);
                    }
                    else
                    {
                        self.body.pop();
                    }
                }
            }
        }

        let wait: f64 = (self.next_step - now).max(0.0);
        ui.request_repaint_after(std::time::Duration::from_secs_f64(wait));

        egui::CentralPanel::default().show(ui, |ui|
        {
            let score_text: String = if self.paused
            {
                format!("Score: {} (PAUSED)", self.score)
            }
            else
            {
                format!("Score: {}", self.score)
            };
            let label_text: egui::RichText = egui::RichText::new(score_text).size(24.0);
            ui.label(label_text);

            let grid_width: f32 = self.grid_x as f32 * self.speed;
            let grid_height: f32 = self.grid_y as f32 * self.speed;
            let border_rect: egui::Rect = egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(grid_width, grid_height),
            );
            let border_stroke: egui::Stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
            ui.painter().rect_stroke(
                border_rect,
                0.0,
                border_stroke,
                egui::StrokeKind::Inside,
            );

            for &(ox, oy) in &self.obstacles
            {
                let obstacle_square: egui::Rect = egui::Rect::from_min_size(
                    egui::pos2(ox, oy),
                    egui::vec2(self.speed, self.speed),
                );
                ui.painter().rect_filled(obstacle_square, 0.0, egui::Color32::GRAY);
            }

            let fruit_square: egui::Rect = egui::Rect::from_min_size(
                egui::pos2(self.fruit.0, self.fruit.1),
                egui::vec2(self.speed, self.speed),
            );
            ui.painter().rect_filled(fruit_square, 0.0, egui::Color32::RED);

            for &(sx, sy) in &self.body
            {
                let square: egui::Rect = egui::Rect::from_min_size(
                    egui::pos2(sx, sy),
                    egui::vec2(self.speed, self.speed),
                );
                ui.painter().rect_filled(square, 0.0, egui::Color32::GREEN);
            }
        });
    }
}