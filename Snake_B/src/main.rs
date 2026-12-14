use eframe::egui;

fn main() -> eframe::Result<()>
{
    let options = eframe::NativeOptions::default();

    eframe::run_native("Snake", options, Box::new(|_cc| Ok(Box::new(SnakeB::default()))))
}

struct SnakeB
{
    x: f32,
    y: f32,
    dir_x: f32,
    dir_y: f32,
    speed: f32,
    time_between_move: f64,
    next_step: f64,
}

impl Default for SnakeB
{
    fn default() -> Self
    {
        Self { x: 90.0, y: 90.0, dir_x: 1.0, dir_y: 0.0, speed: 30.0, time_between_move: 0.3, next_step: 0.0 }
    }
}

impl eframe::App for SnakeB
{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame)
    {
        let now = ui.input(|i| i.time);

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
            self.x += self.dir_x * self.speed;
            self.y += self.dir_y * self.speed;
        }

        let wait = (self.next_step - now).max(0.0);
        ui.request_repaint_after(std::time::Duration::from_secs_f64(wait));

        egui::CentralPanel::default().show(ui, |ui|
        {
            let square = egui::Rect::from_min_size(egui::pos2(self.x, self.y), egui::vec2(30.0, 30.0));
            ui.painter().rect_filled(square, 0.0, egui::Color32::GREEN);
        });
    }
}