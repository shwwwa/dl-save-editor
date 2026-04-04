#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod buff;
pub mod item;
pub mod save;

use crate::buff::BuffTranslations;
use crate::item::ItemTranslations;
use crate::save::Save;
use eframe::egui;
use std::{fs::File, io::BufReader};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 840.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    let save_file_path = "unknown.json";
    let buff_translations_path = "buffs.toml";
    let item_translations_path = "items.toml";
    //let content = std::fs::read_to_string(file_path).unwrap();
    //println!("content: {content}");

    let save: Save = match File::open(save_file_path) {
        Ok(file) => {
            let reader = BufReader::new(file);
            let save = serde_json::from_reader(reader).unwrap();
            println!("Save: {save:#?}");
            save
        }
        Err(err) => {
            eprintln!("Couldn't open the file {save_file_path}: {err}");
            std::process::exit(1);
        }
    };

    let buff_translations = match buff::BuffTranslations::load(buff_translations_path) {
        Ok(buff_translations) => buff_translations,
        Err(err) => {
            eprintln!("Couldn't open the file with buff translations: {err}");
            std::process::exit(2);
        }
    };

    let item_translations = match item::ItemTranslations::load(item_translations_path) {
        Ok(item_translations) => item_translations,
        Err(err) => {
            eprintln!("Couldn't open the file with item translations: {err}");
            std::process::exit(2);
        }
    };

    eframe::run_native(
        "Dying Light Save Editor",
        options,
        Box::new(|_cc| {
            Ok(Box::new(MyApp {
                dropped_files: vec![],
                picked_path: None,
                show_about: false,
                save,
                buff_translations,
                item_translations,
                settings: AppSettings::default(),
            }))
        }),
    )
}

struct AppSettings {
    show_debug_info: bool,
    dark_mode: bool,
    auto_reload: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            show_debug_info: false,
            dark_mode: true,
            auto_reload: false,
        }
    }
}

#[derive(Default)]
struct MyApp {
    dropped_files: Vec<egui::DroppedFile>,
    picked_path: Option<String>,
    show_about: bool,
    save: Save,
    buff_translations: BuffTranslations,
    item_translations: ItemTranslations,
    settings: AppSettings,
}

impl MyApp {
    /** Shows information about the open world. */
    fn show_daytime_stats(&self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Daytime stats");
            ui.horizontal(|ui| {
                ui.label("Days elapsed:".to_string());
                ui.label(
                    egui::RichText::new(format!("{}", self.save.daytime.days_elapsed)).strong(),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Time of day:".to_string());
                ui.label(
                    egui::RichText::new(format!("{:.3}", self.save.daytime.time_of_day)).strong(),
                );
            });
        });
    }

    /** Shows player stats on the screen. */
    fn show_player_stats(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Player stats");
            ui.horizontal(|ui| {
                ui.label("Health:".to_string());
                ui.label(
                    egui::RichText::new(format!("{:.0}/???", self.save.player.health)).strong(),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Cash:".to_string());

                let mut cash_input = self.save.player.inventory.cash.to_string();
                let cash_edit = egui::TextEdit::singleline(&mut cash_input).desired_width(80.);
                let response = ui.add(cash_edit);

                if cash_input.parse::<i32>().is_err() && !cash_input.is_empty() {
                    ui.painter().rect_filled(
                        response.rect,
                        4.,
                        egui::Color32::RED.linear_multiply(0.4),
                    );
                }

                if cash_input.is_empty() {
                    self.save.player.inventory.cash = 0;
                }

                if let Ok(parsed) = cash_input.parse::<i32>() {
                    self.save.player.inventory.cash = parsed;
                }

                ui.label("$".to_string());
            });
        });
    }

    /** Shows active timed buffs on the screen. */
    fn show_active_timed_buffs(&self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Active timed buffs");

            if self.save.player.buffs.is_empty() {
                ui.label(
                    egui::RichText::new("(no active timed buffs)")
                        .italics()
                        .weak(),
                );
                return;
            }

            for buff in &self.save.player.timed_buffs {
                if buff.stacks <= 0 {
                    continue;
                }

                ui.horizontal(|ui| {
                    ui.label("-");
                    ui.label(
                        egui::RichText::new(self.buff_translations.get_name(&buff.name)).strong(),
                    );

                    if buff.stacks > 1 {
                        ui.label(format!("x{}", buff.stacks));
                    }

                    if buff.duration > 0. {
                        ui.label(format!("({:.2}s)", buff.duration));
                    }
                });
            }
        });
    }

    /** Shows active buffs on the screen. */
    fn show_active_buffs(&self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Active buffs");

            if self.save.player.buffs.is_empty() {
                ui.label(egui::RichText::new("(no active buffs)").italics().weak());
                return;
            }

            for buff in &self.save.player.buffs {
                if buff.stacks <= 0 {
                    continue;
                }

                ui.horizontal(|ui| {
                    ui.label("-");
                    ui.label(
                        egui::RichText::new(self.buff_translations.get_name(&buff.name)).strong(),
                    );

                    if buff.stacks > 1 {
                        ui.add_space(8.0);
                        ui.label(format!("x{}", buff.stacks));
                    }
                });
            }
        });
    }

    /** Shows quick slots a.k.a. hotbar on the screen. */
    fn show_quick_slots(&self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Weapons");
            let slots = &self.save.player.inventory.quick_slots;

            if slots.len() > 4 {
                eprintln!("WARNING: found more than 4 quick slots on save file.. slots ignored");
            }

            for (i, item) in slots.iter().enumerate() {
                let (name, description) =
                    self.item_translations.get_name_and_description(&item.name);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:2}", i + 1))
                            .monospace()
                            .background_color(save::get_color(item))
                            .strong(),
                    );

                    ui.label(egui::RichText::new(name).strong())
                        .on_hover_text(description);

                    /* -1 is used when item was given via dev tools in some cases */
                    if item.quantity != 1 && item.quantity != -1 {
                        ui.label(format!("x{}", item.quantity));
                    }
                });
            }

            for i in slots.len()..4 {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:2}", i + 1))
                            .monospace()
                            .strong(),
                    );

                    ui.label(egui::RichText::new("(empty slot)").italics());
                });
            }
        });
    }

    /** Shows equipment slots on the screen. */
    fn show_equipment_slots(&self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.heading("Equipment");
            let slots = &self.save.player.inventory.equipment_slots;

            if slots.len() > 4 {
                eprintln!("WARNING: found more than 4 quick slots on save file.. slots ignored");
            }

            for (i, item) in slots.iter().enumerate() {
                let (name, description) =
                    self.item_translations.get_name_and_description(&item.name);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:2}", i + 1))
                            .monospace()
                            .background_color(save::get_color(item))
                            .strong(),
                    );

                    ui.label(egui::RichText::new(name).strong())
                        .on_hover_text(description);

                    /* -1 is used when item was given via dev tools in some cases */
                    if item.quantity != 1 && item.quantity != -1 {
                        ui.label(format!("x{}", item.quantity));
                    }
                });
            }

            for i in slots.len()..4 {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:2}", i + 1))
                            .monospace()
                            .strong(),
                    );

                    ui.label(egui::RichText::new("(empty slot)").italics());
                });
            }
        });
    }

    /** Shows storage slots. */
    fn show_storage_slots(&self, ui: &mut egui::Ui) {
        let storage = &self.save.player.storage;

        ui.group(|ui| {
            ui.heading("Stash");

            let all_items: Vec<_> = storage
                .items1
                .iter()
                .chain(storage.items2.iter())
                .chain(storage.items3.iter())
                .collect();

            if all_items.is_empty() {
                ui.label(egui::RichText::new("No items in storage").italics().weak());
                return;
            }

            for (i, item) in all_items.iter().enumerate() {
                let (name, description) =
                    self.item_translations.get_name_and_description(&item.name);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:2}", i + 1))
                            .monospace()
                            .background_color(save::get_color(item))
                            .strong(),
                    );
                    ui.label(egui::RichText::new(name).strong())
                        .on_hover_text(description);

                    if item.quantity > 1 {
                        ui.label(format!("x{}", item.quantity));
                    }
                });
            }
        });
    }

    /*
        /** Show dropped files if not empty. */
        fn show_dropped_files(&self, ui: &mut egui::Ui) {
            ui.group(|ui| {
                ui.label(egui::RichText::new("Dropped files:").strong());

                for file in &self.dropped_files {
                    let mut info: String;

                    // Path or name
                    if let Some(path) = &file.path {
                        info = path.display().to_string();
                    } else if !file.name.is_empty() {
                        info = file.name.clone();
                    } else {
                        info = "unknown file".to_owned();
                    }

                    // Extra info
                    let mut extras = Vec::new();
                    if !file.mime.is_empty() {
                        extras.push(format!("type: {}", file.mime));
                    }
                    if let Some(bytes) = &file.bytes {
                        extras.push(format!("{} bytes", bytes.len()));
                    }

                    if !extras.is_empty() {
                        info += &format!("  ({})", extras.join(", "));
                    }

                    ui.label(info);
                }
    });
    }
        */
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.settings.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        // Top menu bar
        egui::TopBottomPanel::top("top_menu").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open...").clicked() {
                        // TODO: implement file picker
                        ui.close();
                    }

                    if ui.button("Save").clicked() {
                        ui.close();
                    }

                    if ui.button("Import").clicked() {
                        ui.close();
                    }

                    ui.menu_button("Export", |ui| {
                        if ui.button("Export here").clicked() {
                            ui.close();
                        }

                        if ui.button("Export as..").clicked() {
                            ui.close();
                        }
                    });

                    ui.separator();

                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Settings", |ui| {
                    ui.checkbox(&mut self.settings.show_debug_info, "Show debug information");
                    ui.checkbox(&mut self.settings.dark_mode, "Dark mode (experimental)");
                    ui.checkbox(&mut self.settings.auto_reload, "Auto-reload save on change");

                    ui.separator();

                    if ui.button("Reset settings").clicked() {
                        self.settings = Default::default();
                        ui.close();
                    }
                });

                ui.menu_button("About", |ui| {
                    if ui.button("About save editor...").clicked() {
                        self.show_about = true;
                        ui.close();
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_min_width(600.);
            ui.heading("Dying Light Save Editor");
            ui.separator();

            // Show picked file (via dialog)
            if let Some(path) = &self.picked_path {
                ui.horizontal(|ui| {
                    ui.label("Picked file:");
                    ui.monospace(path);
                });
            }

            ui.add_space(12.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                // Main horizontal layout
                ui.horizontal(|ui| {
                    // Left / main content (takes most of the space)
                    ui.vertical(|ui| {
                        ui.set_max_width(400.0);
                        ui.heading("Save Overview");
                        ui.add_space(16.0);
                        self.show_daytime_stats(ui);
                        self.show_player_stats(ui);
                        self.show_active_timed_buffs(ui);
                        self.show_active_buffs(ui);
                    });

                    ui.separator(); // nice vertical line between sections

                    // Right content
                    ui.vertical(|ui| {
                        ui.set_min_width(280.0);
                        ui.set_max_width(400.0);
                        self.show_quick_slots(ui);
                        self.show_equipment_slots(ui);
                        ui.separator();
                        self.show_storage_slots(ui);
                    });
                });
            });

            ui.separator();
            // Show dropped files
            if !self.dropped_files.is_empty() {
                //self.show_dropped_files(ui);
            }
        });

        // About window logic
        egui::Window::new("About Save Viewer")
            .open(&mut self.show_about)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Dying Light Save Viewer");
                    ui.label("Version 0.1.0");
                    ui.add_space(12.0);

                    ui.label(egui::RichText::new("Made by caffidev").strong());
                    ui.label("A simple save file viewer/editor for Dying Light.");
                    ui.add_space(8.0);

                    ui.hyperlink_to("GitHub", "https://github.com/shwwwa/dl-save-editor");
                    ui.add_space(12.0);
                });
            });

        /*
            // Drag & drop preview overlay + collection
            preview_files_being_dropped(ctx);

            // Collect the dropped files when drop is completed
            ctx.input(|input| {
            if !input.raw.dropped_files.is_empty() {
            self.dropped_files = input.raw.dropped_files.clone();
        }
        });
            */
    }
}

/* DISABLED
fn preview_files_being_dropped(ctx: &egui::Context) {
    use egui::{Align2, Color32, FontId, Id, LayerId, Order};

    if ctx.input(|i| i.raw.hovered_files.is_empty()) {
        return;
    }

    let text = ctx.input(|i| {
        let mut text = String::from("Dropping files:\n");
        for file in &i.raw.hovered_files {
            if let Some(path) = &file.path {
                text += &format!("\n  {}", path.display());
            } else if !file.mime.is_empty() {
                text += &format!("\n  {}", file.mime);
            } else {
                text += "\n  unknown";
            }
        }
        text
    });

    let painter = ctx.layer_painter(LayerId::new(
        Order::Foreground,
        Id::new("file_drop_preview"),
    ));

    let screen_rect = ctx.input(|i| i.viewport().inner_rect).unwrap();

    painter.rect_filled(screen_rect, 0.0, Color32::from_black_alpha(180));

    painter.text(
        screen_rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
}

*/
