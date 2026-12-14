use eframe::egui;

fn main() -> eframe::Result<()>
{
    let options: eframe::NativeOptions = eframe::NativeOptions::default();

    eframe::run_native("Snake", options, Box::new(|_cc| Ok(Box::new(SnakeB::default()))))
}

struct SnakeB
{
    body: Vec<(f32, f32)>,
    fruit: (f32, f32),
    dir_x: f32,
    dir_y: f32,
    speed: f32,
    grid_x: usize,
    grid_y: usize,
    time_between_move: f64,
    next_step: f64,
}

impl Default for SnakeB
{
    fn default() -> Self
    {
        Self
        {
            body: vec![(90.0, 90.0), (60.0, 90.0), (30.0, 90.0)],
            fruit: (240.0, 90.0),
            dir_x: 1.0,
            dir_y: 0.0,
            speed: 30.0,
            grid_x: 20,
            grid_y: 20,
            time_between_move: 0.3,
            next_step: 0.0,
        }
    }
}

impl eframe::App for SnakeB
{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame)
    {
        let now: f64 = ui.input(|i| i.time);

        ui.input(|i|
        {
            if i.key_pressed(egui::Key::ArrowRight) { self.dir_x = 1.0;  self.dir_y = 0.0; }
            if i.key_pressed(egui::Key::ArrowLeft)  { self.dir_x = -1.0; self.dir_y = 0.0; }
            if i.key_pressed(egui::Key::ArrowDown)  { self.dir_x = 0.0;  self.dir_y = 1.0; }
            if i.key_pressed(egui::Key::ArrowUp)    { self.dir_x = 0.0;  self.dir_y = -1.0; }
        });

        if now >= self.next_step
        {
            self.next_step = now + self.time_between_move;
            if let Some(&(hx, hy)) = self.body.first()
            {
                let next_head: (f32, f32) = (hx + self.dir_x * self.speed, hy + self.dir_y * self.speed);
                let ate_fruit: bool = next_head == self.fruit;

                self.body.insert(0, next_head);

                if ate_fruit
                {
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

        let wait: f64 = (self.next_step - now).max(0.0);
        ui.request_repaint_after(std::time::Duration::from_secs_f64(wait));

        egui::CentralPanel::default().show(ui, |ui|
        {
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