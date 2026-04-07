#![windows_subsystem = "windows"]

use std::collections::HashMap;
use std::path::PathBuf;

type BlockId = String;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
enum ContentBlock {
    Text { id: BlockId, text: String },
    Image { id: BlockId, path: PathBuf },
}

#[derive(serde::Serialize, serde::Deserialize)]
struct NiaMemoFile {
    version: u32,
    blocks: Vec<ContentBlock>,
}

fn new_block_id() -> BlockId {
    uuid::Uuid::new_v4().to_string()
}

fn new_text_block(text: String) -> ContentBlock {
    ContentBlock::Text {
        id: new_block_id(),
        text,
    }
}

fn new_image_block(path: PathBuf) -> ContentBlock {
    ContentBlock::Image {
        id: new_block_id(),
        path,
    }
}

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp"];

fn is_image_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

struct NiaMemo {
    blocks: Vec<ContentBlock>,
    file_path: Option<PathBuf>,
    modified: bool,
    texture_cache: HashMap<BlockId, (egui::TextureHandle, [u32; 2])>,
}

impl Default for NiaMemo {
    fn default() -> Self {
        Self {
            blocks: vec![new_text_block(String::new())],
            file_path: None,
            modified: false,
            texture_cache: HashMap::new(),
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
        self.blocks = vec![new_text_block(String::new())];
        self.file_path = None;
        self.modified = false;
        self.texture_cache.clear();
    }

    fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Nia Memo", &["niamemo"])
            .add_filter("Text", &["txt", "md", "rs", "toml", "json", "nix"])
            .add_filter("All", &["*"])
            .pick_file()
        {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(doc) = serde_json::from_str::<NiaMemoFile>(&content) {
                    self.blocks = doc.blocks;
                } else {
                    self.blocks = vec![new_text_block(content)];
                }
                self.file_path = Some(path);
                self.modified = false;
                self.texture_cache.clear();
            }
        }
    }

    fn save_file(&mut self) {
        if let Some(path) = &self.file_path {
            let doc = NiaMemoFile {
                version: 1,
                blocks: self.blocks.clone(),
            };
            if let Ok(json) = serde_json::to_string_pretty(&doc) {
                if std::fs::write(path, json).is_ok() {
                    self.modified = false;
                }
            }
        } else {
            self.save_file_as();
        }
    }

    fn save_file_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Nia Memo", &["niamemo"])
            .add_filter("All", &["*"])
            .save_file()
        {
            self.file_path = Some(path);
            self.save_file();
        }
    }

    fn insert_image_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "bmp"])
            .add_filter("All", &["*"])
            .pick_file()
        {
            self.insert_image(path);
        }
    }

    fn insert_image(&mut self, path: PathBuf) {
        if image::open(&path).is_err() {
            return;
        }
        self.blocks.push(new_image_block(path));
        self.blocks.push(new_text_block(String::new()));
        self.modified = true;
    }

    fn remove_block(&mut self, idx: usize) {
        if idx < self.blocks.len() {
            if let ContentBlock::Image { id, .. } = &self.blocks[idx] {
                self.texture_cache.remove(id);
            }
            self.blocks.remove(idx);

            // Merge adjacent text blocks
            if idx > 0 && idx < self.blocks.len() {
                if let (
                    ContentBlock::Text { text: prev, .. },
                    ContentBlock::Text { text: next, .. },
                ) = (&self.blocks[idx - 1], &self.blocks[idx])
                {
                    let merged = format!("{}{}", prev, next);
                    if let ContentBlock::Text { text, .. } = &mut self.blocks[idx - 1] {
                        *text = merged;
                    }
                    self.blocks.remove(idx);
                }
            }

            // Ensure at least one text block
            if self.blocks.is_empty() {
                self.blocks.push(new_text_block(String::new()));
            }

            self.modified = true;
        }
    }
}

fn get_or_load_texture<'a>(
    cache: &'a mut HashMap<BlockId, (egui::TextureHandle, [u32; 2])>,
    ctx: &egui::Context,
    block_id: &str,
    path: &PathBuf,
) -> Option<&'a (egui::TextureHandle, [u32; 2])> {
    if !cache.contains_key(block_id) {
        let img = image::open(path).ok()?.to_rgba8();
        let (w, h) = img.dimensions();
        let color_image =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
        let handle = ctx.load_texture(
            format!("img-{}", block_id),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        cache.insert(block_id.to_string(), (handle, [w, h]));
    }
    cache.get(block_id)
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
            if ctx.input(|i| i.key_pressed(egui::Key::I)) {
                self.insert_image_dialog();
            }
        }

        // Drag & drop
        let dropped_files: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .filter(|p| is_image_file(p))
                .collect()
        });
        for path in dropped_files {
            self.insert_image(path);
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
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add(egui::Button::new("Insert Image...").shortcut_text("Ctrl+I"))
                        .clicked()
                    {
                        self.insert_image_dialog();
                        ui.close_menu();
                    }
                });
            });
        });

        let mut action: Option<usize> = None;

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (idx, block) in self.blocks.iter_mut().enumerate() {
                    match block {
                        ContentBlock::Text { id, text } => {
                            let response = ui.add(
                                egui::TextEdit::multiline(text)
                                    .desired_width(f32::INFINITY)
                                    .font(egui::TextStyle::Monospace)
                                    .lock_focus(false)
                                    .id_salt(id.as_str()),
                            );
                            if response.changed() {
                                self.modified = true;
                            }
                        }
                        ContentBlock::Image { id, path } => {
                            let available_width = ui.available_width().min(800.0);

                            if let Some((handle, [w, h])) =
                                get_or_load_texture(&mut self.texture_cache, ctx, id, path)
                            {
                                let scale = (available_width / *w as f32).min(1.0);
                                let display_size = egui::vec2(*w as f32 * scale, *h as f32 * scale);
                                ui.image(egui::load::SizedTexture::new(handle.id(), display_size));
                            } else {
                                ui.colored_label(
                                    egui::Color32::RED,
                                    format!(
                                        "[Image not found: {}]",
                                        path.file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default()
                                    ),
                                );
                            }

                            ui.horizontal(|ui| {
                                ui.weak(
                                    path.file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_default(),
                                );
                                if ui.small_button("🗑 Remove").clicked() {
                                    action = Some(idx);
                                }
                            });
                        }
                    }
                }
            });
        });

        if let Some(idx) = action {
            self.remove_block(idx);
        }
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
