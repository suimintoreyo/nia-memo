use std::path::PathBuf;

struct NiaMemo {
    text: String,
    file_path: Option<PathBuf>,
    modified: bool,
}

impl Default for NiaMemo {
    fn default() -> Self {
        Self {
            text: String::new(),
            file_path: None,
            modified: false,
        }
    }
}

impl NiaMemo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self::default()
    }

    fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string());
        if self.modified {
            format!("*{} - nia-memo", name)
        } else {
            format!("{} - nia-memo", name)
        }
    }

    fn new_file(&mut self) {
        self.text.clear();
        self.file_path = None;
        self.modified = false;
    }

    fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt", "md", "rs", "toml", "json", "nix"])
            .add_filter("All", &["*"])
            .pick_file()
        {
            if let Ok(content) = std::fs::read_to_string(&path) {
                self.text = content;
                self.file_path = Some(path);
                self.modified = false;
            }
        }
    }

    fn save_file(&mut self) {
        if let Some(path) = &self.file_path {
            if std::fs::write(path, &self.text).is_ok() {
                self.modified = false;
            }
        } else {
            self.save_file_as();
        }
    }

    fn save_file_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt"])
            .add_filter("All", &["*"])
            .save_file()
        {
            if std::fs::write(&path, &self.text).is_ok() {
                self.file_path = Some(path);
                self.modified = false;
            }
        }
    }
}

impl eframe::App for NiaMemo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keyboard shortcuts
        let ctrl = ctx.input(|i| i.modifiers.ctrl);
        if ctrl {
            if ctx.input(|i| i.key_pressed(egui::Key::N)) {
                self.new_file();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::O)) {
                self.open_file();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::S)) {
                if ctx.input(|i| i.modifiers.shift) {
                    self.save_file_as();
                } else {
                    self.save_file();
                }
            }
        }

        // Update window title
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title()));

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui
                        .add(egui::Button::new("New").shortcut_text("Ctrl+N"))
                        .clicked()
                    {
                        self.new_file();
                        ui.close_menu();
                    }
                    if ui
                        .add(egui::Button::new("Open...").shortcut_text("Ctrl+O"))
                        .clicked()
                    {
                        self.open_file();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui
                        .add(egui::Button::new("Save").shortcut_text("Ctrl+S"))
                        .clicked()
                    {
                        self.save_file();
                        ui.close_menu();
                    }
                    if ui
                        .add(egui::Button::new("Save As...").shortcut_text("Ctrl+Shift+S"))
                        .clicked()
                    {
                        self.save_file_as();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let response = ui.add(
                    egui::TextEdit::multiline(&mut self.text)
                        .desired_width(f32::INFINITY)
                        .desired_rows(50)
                        .font(egui::TextStyle::Monospace)
                        .lock_focus(true),
                );
                if response.changed() {
                    self.modified = true;
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("nia-memo"),
        ..Default::default()
    };
    eframe::run_native(
        "nia-memo",
        options,
        Box::new(|cc| Ok(Box::new(NiaMemo::new(cc)))),
    )
}
