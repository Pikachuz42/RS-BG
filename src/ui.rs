use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Margin, RichText,
    Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};

use crate::app::{BorderlessApp, LaunchPhase, StatusKind, Tab};
use crate::config::{Favorite, Theme, WindowArea};
use crate::library::GameSource;
use crate::win;

struct Palette {
    dark: bool,
    bg: Color32,
    panel: Color32,
    card: Color32,
    card_hover: Color32,
    input: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    accent_soft: Color32,
    success: Color32,
    warning: Color32,
    danger: Color32,
    topmost: Color32,
}

impl Palette {
    fn new(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Self {
                dark: true,
                bg: Color32::from_rgb(10, 14, 21),
                panel: Color32::from_rgb(16, 22, 31),
                card: Color32::from_rgb(21, 29, 41),
                card_hover: Color32::from_rgb(27, 37, 52),
                input: Color32::from_rgb(12, 18, 26),
                border: Color32::from_rgb(38, 49, 66),
                text: Color32::from_rgb(231, 237, 246),
                muted: Color32::from_rgb(139, 151, 171),
                accent: Color32::from_rgb(94, 134, 255),
                accent_soft: Color32::from_rgb(30, 45, 78),
                success: Color32::from_rgb(65, 214, 164),
                warning: Color32::from_rgb(244, 184, 96),
                danger: Color32::from_rgb(255, 107, 122),
                topmost: Color32::from_rgb(180, 140, 255),
            },
            Theme::Light => Self {
                dark: false,
                bg: Color32::from_rgb(243, 246, 251),
                panel: Color32::from_rgb(255, 255, 255),
                card: Color32::from_rgb(248, 250, 254),
                card_hover: Color32::from_rgb(238, 243, 250),
                input: Color32::from_rgb(255, 255, 255),
                border: Color32::from_rgb(218, 225, 236),
                text: Color32::from_rgb(22, 32, 51),
                muted: Color32::from_rgb(101, 114, 138),
                accent: Color32::from_rgb(61, 109, 255),
                accent_soft: Color32::from_rgb(229, 236, 255),
                success: Color32::from_rgb(20, 163, 120),
                warning: Color32::from_rgb(190, 120, 20),
                danger: Color32::from_rgb(214, 51, 74),
                topmost: Color32::from_rgb(126, 84, 220),
            },
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: Theme) {
    let palette = Palette::new(theme);
    let egui_theme = match theme {
        Theme::Dark => egui::Theme::Dark,
        Theme::Light => egui::Theme::Light,
    };
    let preference = match theme {
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::Light => egui::ThemePreference::Light,
    };
    ctx.set_theme(preference);
    ctx.style_mut_of(egui_theme, |style| {
        style.visuals = if palette.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        style.visuals.override_text_color = Some(palette.text);
        style.visuals.weak_text_color = Some(palette.muted);
        style.visuals.panel_fill = palette.bg;
        style.visuals.window_fill = palette.panel;
        style.visuals.faint_bg_color = palette.card;
        style.visuals.extreme_bg_color = palette.input;
        style.visuals.hyperlink_color = palette.accent;
        style.visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
        style.visuals.selection.stroke = Stroke::new(1.0, palette.accent);
        style.visuals.window_stroke = Stroke::new(1.0, palette.border);
        style.visuals.window_corner_radius = CornerRadius::same(12);
        style.visuals.menu_corner_radius = CornerRadius::same(8);
        style.visuals.widgets.noninteractive.bg_fill = palette.card;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.muted);
        style.visuals.widgets.inactive.weak_bg_fill = palette.card;
        style.visuals.widgets.inactive.bg_fill = palette.input;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
        style.visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        style.visuals.widgets.hovered.weak_bg_fill = palette.card_hover;
        style.visuals.widgets.hovered.bg_fill = palette.card_hover;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
        style.visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        style.visuals.widgets.active.weak_bg_fill = palette.accent_soft;
        style.visuals.widgets.active.bg_fill = palette.accent_soft;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.accent);
        style.visuals.widgets.active.corner_radius = CornerRadius::same(8);
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.interact_size = Vec2::new(40.0, 30.0);
        style.spacing.window_margin = Margin::same(16);
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(22.0, FontFamily::Proportional),
        );
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        );
    });
}

pub fn draw(app: &mut BorderlessApp, ui: &mut Ui) {
    let palette = Palette::new(app.theme());
    top_bar(app, ui, &palette);
    bottom_bar(app, ui, &palette);
    side_panel(app, ui, &palette);
    central_panel(app, ui, &palette);
    modals(app, ui.ctx(), &palette);
}

fn top_bar(app: &mut BorderlessApp, root: &mut Ui, p: &Palette) {
    egui::Panel::top("top_bar")
        .exact_size(76.0)
        .frame(
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::symmetric(22, 12)),
        )
        .show(root, |ui| {
            ui.horizontal(|ui| {
                let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                ui.painter()
                    .rect_filled(logo_rect, CornerRadius::same(11), p.accent);
                ui.painter().text(
                    logo_rect.center(),
                    Align2::CENTER_CENTER,
                    "B",
                    FontId::proportional(23.0),
                    Color32::WHITE,
                );
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("RustBorderless")
                            .size(21.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new("Window control for Windows")
                            .size(11.5)
                            .color(p.muted),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(ghost_button("Hide", p))
                        .on_hover_text("Hide the RustBorderless window without closing it")
                        .clicked()
                    {
                        app.hide_to_tray(ui.ctx());
                    }
                    ui.add_space(8.0);
                    if ui
                        .add(secondary_button("Refresh", p))
                        .on_hover_text("Re-scan the desktop for windows")
                        .clicked()
                    {
                        app.refresh_windows();
                    }
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(20))
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dot.center(), 4.0, p.success);
                                ui.label(
                                    RichText::new(format!("{} windows", app.windows.len()))
                                        .size(12.0)
                                        .color(p.muted),
                                );
                            });
                        });
                });
            });
        });
}

fn bottom_bar(app: &BorderlessApp, root: &mut Ui, p: &Palette) {
    egui::Panel::bottom("status_bar")
        .exact_size(32.0)
        .frame(
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::symmetric(18, 6)),
        )
        .show(root, |ui| {
            ui.horizontal(|ui| {
                let color = status_color(app.status.kind, p);
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, color);
                ui.label(RichText::new(&app.status.message).size(11.5).color(
                    if app.status.kind == StatusKind::Error {
                        p.danger
                    } else {
                        p.muted
                    },
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if app.dirty {
                        ui.label(RichText::new("unsaved changes").size(11.0).color(p.warning));
                    }
                    ui.label(
                        RichText::new(
                            app.config_file
                                .path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "config.toml".into()),
                        )
                        .size(11.0)
                        .color(p.muted),
                    );
                });
            });
        });
}

fn side_panel(app: &mut BorderlessApp, root: &mut Ui, p: &Palette) {
    egui::Panel::left("sidebar")
        .resizable(true)
        .default_size(360.0)
        .size_range(300.0..=470.0)
        .frame(
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::same(16)),
        )
        .show(root, |ui| {
            nav(app, ui, p);
            ui.add_space(10.0);
            match app.tab {
                Tab::Library => library_sidebar(app, ui, p),
                Tab::Windows => windows_sidebar(app, ui, p),
                Tab::Profiles => favorites_sidebar(app, ui, p),
                Tab::Settings => settings_sidebar(app, ui, p),
            }
        });
}

fn nav(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    let width = (ui.available_width() - 30.0) / 4.0;
    ui.horizontal(|ui| {
        for (tab, label) in [
            (Tab::Library, "Library"),
            (Tab::Windows, "Windows"),
            (Tab::Profiles, "Profiles"),
            (Tab::Settings, "Settings"),
        ] {
            let selected = app.tab == tab;
            let text =
                RichText::new(label)
                    .size(12.5)
                    .color(if selected { p.accent } else { p.muted });
            let button = egui::Button::new(text)
                .frame(false)
                .fill(if selected {
                    p.accent_soft
                } else {
                    Color32::TRANSPARENT
                })
                .corner_radius(CornerRadius::same(8));
            if ui.add_sized([width, 32.0], button).clicked() {
                app.tab = tab;
            }
        }
    });
}

fn library_sidebar(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("GAME LIBRARY  {}", app.steam_games.len()))
                .size(10.5)
                .strong()
                .color(p.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(ghost_button("Refresh", p)).clicked() {
                app.reload_library();
            }
            if ui.add(ghost_button("Add", p)).clicked() {
                app.open_add_game();
            }
        });
    });
    ui.add_space(4.0);
    ui.add(
        egui::TextEdit::singleline(&mut app.game_search)
            .hint_text("Search Steam, Riot, and manual games")
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);

    if let Some(error) = &app.steam_error {
        empty_hint(ui, p, "Game library not found", error);
        if ui.add(secondary_button("Retry", p)).clicked() {
            app.reload_library();
        }
        return;
    }

    let games = app.filtered_games();
    if games.is_empty() {
        empty_hint(
            ui,
            p,
            "No installed games",
            "Install a Steam/Riot game, or add a manual game entry.",
        );
        return;
    }

    let mut clicked = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for game in &games {
                let selected = app.selected_game.as_deref() == Some(game.id.as_str());
                let has_profile = app.profile_for_game(game).is_some();
                let running = app
                    .pending_launch
                    .as_ref()
                    .is_some_and(|pending| pending.game_id == game.id);
                let fill = if selected { p.accent_soft } else { p.card };
                let stroke = if selected { p.accent } else { p.border };
                let inner = egui::Frame::new()
                    .fill(fill)
                    .stroke(Stroke::new(1.0, stroke))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            cover(ui, p, app.game_icon(ui.ctx(), game), &game.name);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(truncate(&game.name, 32))
                                        .size(12.5)
                                        .strong()
                                        .color(p.text),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{}  |  {}  |  {}",
                                        game.source_label(),
                                        game.meta_label(),
                                        format_size(game.size_on_disk)
                                    ))
                                    .size(10.0)
                                    .color(p.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if running {
                                    pill(ui, "RUNNING", p.warning);
                                } else if has_profile {
                                    pill(ui, "PROFILE", p.success);
                                }
                            });
                        });
                    });
                let response = ui.interact(
                    inner.response.rect,
                    ui.scope_id().with(("game", game.id.as_str())),
                    Sense::click(),
                );
                if response.clicked() {
                    clicked = Some(game.id.clone());
                }
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.add_space(6.0);
            }
        });

    if let Some(id) = clicked {
        app.select_game(id);
    }
}

fn library_main(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    let Some(game) = app.selected_game_info().cloned() else {
        empty_state(
            ui,
            p,
            "Build your game library",
            "RustBorderless reads installed Steam and Riot games locally. Pick one to configure its launch area.",
            "Refresh game library",
            || app.reload_library(),
        );
        return;
    };

    let profile = app
        .profile_for_game(&game)
        .and_then(|index| app.config().favorites.get(index))
        .cloned();
    let running = app.game_window(&game).is_some();
    let unsaved = profile
        .as_ref()
        .map(Favorite::settings)
        .is_some_and(|saved| saved != app.library_edit);

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(&game.name).size(25.0).strong().color(p.text));
            ui.label(
                RichText::new(format!(
                    "{}  |  {}  |  {}",
                    game.source_label(),
                    game.meta_label(),
                    game.install_dir.display()
                ))
                .size(11.5)
                .color(p.muted),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if running {
                pill(ui, "RUNNING", p.warning);
            }
            match &profile {
                Some(profile) if profile.executable_missing() => {
                    pill(ui, "EXE MISSING", p.danger);
                }
                Some(_) => pill(ui, "PROFILE", p.success),
                None => pill(ui, "NOT SET", p.muted),
            }
        });
    });

    ui.add_space(14.0);

    if app.pending_launch.is_some() {
        launch_panel(app, ui, p);
        ui.add_space(14.0);
    }

    card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Profile").size(12.0).color(p.muted));
                    match &profile {
                        Some(profile) if !profile.process.trim().is_empty() => {
                            ui.label(
                                RichText::new(profile.process.trim())
                                    .size(12.0)
                                    .strong()
                                    .color(p.text),
                            );
                        }
                        Some(profile) => {
                            ui.label(
                                RichText::new(format!(
                                    "Any window in {}",
                                    profile
                                        .install_dir
                                        .as_deref()
                                        .unwrap_or("the install folder")
                                ))
                                .size(12.0)
                                .color(p.text),
                            );
                        }
                        None => {
                            ui.label(
                                RichText::new("Not configured yet — launch once or save the profile.")
                                    .size(12.0)
                                    .color(p.muted),
                            );
                        }
                    }
                });
                if let Some(exe) = profile
                    .as_ref()
                    .and_then(|profile| profile.exe_path.as_deref())
                {
                    let missing = profile.as_ref().is_some_and(Favorite::executable_missing);
                    ui.label(RichText::new(truncate(exe, 70)).size(10.5).color(if missing {
                        p.danger
                    } else {
                        p.muted
                    }))
                    .on_hover_text(exe);
                    if missing {
                        ui.label(
                            RichText::new("The saved executable is gone — re-detect it.")
                                .size(10.5)
                                .color(p.warning),
                        );
                    }
                } else if profile.is_some() {
                    ui.label(
                        RichText::new("Matches any window in the game folder until a launch pins it.")
                            .size(10.5)
                            .color(p.muted),
                    );
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (label, hint) = if running {
                    (
                        "Apply to running game",
                        "Apply this area to the game that is already running and pin its executable.",
                    )
                } else {
                    (
                        "Re-detect exe",
                        "Read the executable from the install folder and update the profile.",
                    )
                };
                if ui
                    .add(secondary_button(label, p))
                    .on_hover_text(hint)
                    .clicked()
                {
                    app.refresh_game_executable();
                }
            });
        });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Launch area",
            "The game will open in this rectangle on the selected monitor.",
        );
        ui.add_space(8.0);
        area_editor(ui, p, &mut app.library_edit.area, "library");
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Options",
            "Applied when the game window is detected.",
        );
        ui.add_space(8.0);
        egui::Grid::new("library_options")
            .num_columns(2)
            .spacing([28.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Behavior").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    ui.add(egui::Checkbox::new(
                        &mut app.library_edit.topmost,
                        "Always on top",
                    ));
                    ui.add(egui::Checkbox::new(
                        &mut app.library_edit.remove_menu,
                        "Remove menus",
                    ));
                });
                ui.end_row();

                ui.label(RichText::new("System").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    ui.add(egui::Checkbox::new(
                        &mut app.library_edit.hide_taskbar,
                        "Hide taskbar",
                    ));
                    ui.add(egui::Checkbox::new(
                        &mut app.library_edit.hide_cursor,
                        "Hide cursor",
                    ));
                    ui.add(egui::Checkbox::new(
                        &mut app.library_edit.mute_background,
                        "Mute in background",
                    ));
                });
                ui.end_row();

                ui.label(RichText::new("Compatibility").size(12.0).color(p.muted));
                ui.add(egui::Checkbox::new(
                    &mut app.library_edit.strip_extra_styles,
                    "Strip extra window styles",
                ));
                ui.end_row();
            });
    });

    ui.add_space(14.0);
    ui.horizontal(|ui| {
        let can_launch = app.pending_launch.is_none();
        if ui
            .add_enabled(can_launch, primary_button("Launch & apply", p))
            .on_hover_text("Launch the game and apply this area when its window appears")
            .clicked()
        {
            app.launch_selected_game();
        }
        if ui
            .add_enabled(can_launch, secondary_button("Launch only", p))
            .clicked()
        {
            app.launch_selected_game_only();
        }
        if ui.add(secondary_button("Save profile", p)).clicked() {
            app.save_library_profile();
        }
        if ui.add(ghost_button("Open game folder", p)).clicked() {
            app.open_game_folder();
        }
        if matches!(&game.source, GameSource::Manual { .. }) {
            let manual_index = app
                .config()
                .manual_games
                .iter()
                .position(|entry| entry.id() == game.id);
            if let Some(index) = manual_index {
                if ui.add(ghost_button("Edit entry", p)).clicked() {
                    app.edit_manual_game(index);
                }
                if ui.add(danger_button("Remove entry", p)).clicked() {
                    app.delete_manual_game(index);
                }
            }
        }
    });
    ui.add_space(6.0);
    let (hint, hint_color) = if unsaved {
        (
            "Unsaved changes — press Save profile to keep them.",
            p.warning,
        )
    } else {
        (
            "Launch & apply launches the game, finds its window, applies this area, and saves it to the profile.",
            p.muted,
        )
    };
    ui.label(RichText::new(hint).size(10.5).color(hint_color));
}

fn launch_panel(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    let Some(pending) = &app.pending_launch else {
        return;
    };
    let mut choose = None;
    let mut cancel = false;

    card(ui, p, |ui| {
        section_header(ui, p, "Launch status", &pending.game_name);
        ui.add_space(6.0);
        match &pending.phase {
            LaunchPhase::Waiting => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let text = match &pending.detected {
                        Some(process) => format!("Detected {process} — applying..."),
                        None => "Waiting for the game window...".to_string(),
                    };
                    ui.label(RichText::new(text).size(12.0).color(p.muted));
                });
            }
            LaunchPhase::ChooseWindow => {
                ui.label(
                    RichText::new("Which window belongs to the game?")
                        .size(12.0)
                        .strong()
                        .color(p.text),
                );
                ui.add_space(4.0);
                for candidate in &pending.candidates {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(truncate(&candidate.title, 52))
                                    .size(11.5)
                                    .color(p.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{}  |  {}x{}",
                                    candidate.process, candidate.rect.w, candidate.rect.h
                                ))
                                .size(10.0)
                                .color(p.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(ghost_button("Use this window", p)).clicked() {
                                choose = Some(candidate.key());
                            }
                        });
                    });
                }
            }
            LaunchPhase::Failed(error) => {
                ui.label(RichText::new(error).size(11.5).color(p.danger));
            }
        }
        ui.add_space(8.0);
        if ui.add(secondary_button("Cancel", p)).clicked() {
            cancel = true;
        }
    });

    if let Some(key) = choose {
        app.choose_launch_window(key);
    } else if cancel {
        app.cancel_launch();
    }
}

fn cover(ui: &mut Ui, p: &Palette, texture: Option<egui::TextureHandle>, name: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(38.0, 52.0), Sense::hover());
    if let Some(texture) = texture {
        ui.put(
            rect,
            egui::Image::new(&texture)
                .fit_to_exact_size(rect.size())
                .corner_radius(CornerRadius::same(7)),
        );
        return;
    }
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), p.accent_soft);
    let letter = name.chars().next().unwrap_or('?').to_string();
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        letter,
        FontId::proportional(16.0),
        p.accent,
    );
}

fn format_size(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    if bytes == 0 {
        "installed".into()
    } else if bytes as f64 >= GB {
        format!("{:.1} GB", bytes as f64 / GB)
    } else {
        format!("{} MB", bytes / (1024 * 1024))
    }
}

fn windows_sidebar(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    ui.add(
        egui::TextEdit::singleline(&mut app.search)
            .hint_text("Search title or process")
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);

    let filtered = app.filtered_windows();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("OPEN WINDOWS  {}", filtered.len()))
                .size(10.5)
                .strong()
                .color(p.muted),
        );
    });
    ui.add_space(4.0);

    if filtered.is_empty() {
        empty_hint(
            ui,
            p,
            "No matching windows",
            "Start a game, then press Refresh. The list updates automatically.",
        );
        return;
    }

    let mut clicked = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for window in &filtered {
                let key = window.key();
                let selected = app.selected_window == Some(key);
                let fill = if selected { p.accent_soft } else { p.card };
                let stroke = if selected { p.accent } else { p.border };
                let inner = egui::Frame::new()
                    .fill(fill)
                    .stroke(Stroke::new(1.0, stroke))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(11))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(truncate(&window.title, 46))
                                        .size(13.0)
                                        .strong()
                                        .color(p.text),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{}  |  {}x{}",
                                        truncate(&window.process, 22),
                                        window.rect.w,
                                        window.rect.h
                                    ))
                                    .size(10.5)
                                    .color(p.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if window.topmost {
                                    pill(ui, "TOP", p.topmost);
                                }
                                if window.borderless {
                                    pill(ui, "BORDERLESS", p.success);
                                }
                            });
                        });
                    });
                let response = ui.interact(
                    inner.response.rect,
                    ui.scope_id().with(("window", key)),
                    Sense::click(),
                );
                if response.clicked() {
                    clicked = Some(key);
                }
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.add_space(6.0);
            }
        });

    if let Some(key) = clicked {
        app.select_window(key);
    }
}

fn favorites_sidebar(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("PROFILES  {}", app.config().favorites.len()))
                .size(10.5)
                .strong()
                .color(p.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(ghost_button("+ New", p))
                .on_hover_text("Create a profile")
                .clicked()
            {
                app.new_favorite();
            }
        });
    });
    ui.add_space(4.0);

    if app.config().favorites.is_empty() {
        empty_hint(
            ui,
            p,
            "No profiles yet",
            "Select a window or Steam game and save its layout as a profile.",
        );
        return;
    }

    let favorites = app.config().favorites.clone();
    let mut clicked = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (index, favorite) in favorites.iter().enumerate() {
                let selected = app.selected_favorite == Some(index);
                let fill = if selected { p.accent_soft } else { p.card };
                let stroke = if selected { p.accent } else { p.border };
                let inner = egui::Frame::new()
                    .fill(fill)
                    .stroke(Stroke::new(1.0, stroke))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(11))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(truncate(&favorite.name, 34))
                                        .size(13.0)
                                        .strong()
                                        .color(p.text),
                                );
                                let area = favorite
                                    .area
                                    .as_ref()
                                    .map(|area| {
                                        if area.is_full_monitor() {
                                            format!("full monitor {}", area.monitor + 1)
                                        } else {
                                            format!(
                                                "{}x{} on monitor {}",
                                                area.width,
                                                area.height,
                                                area.monitor + 1
                                            )
                                        }
                                    })
                                    .unwrap_or_else(|| {
                                        format!("{}x{}", favorite.width, favorite.height)
                                    });
                                ui.label(
                                    RichText::new(format!(
                                        "{}  |  {}",
                                        truncate(&favorite.target_label(), 24),
                                        area
                                    ))
                                    .size(10.5)
                                    .color(p.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !favorite.enabled {
                                    pill(ui, "OFF", p.muted);
                                }
                                if favorite.topmost {
                                    pill(ui, "TOP", p.topmost);
                                }
                            });
                        });
                    });
                let response = ui.interact(
                    inner.response.rect,
                    ui.scope_id().with(("Profile", index)),
                    Sense::click(),
                );
                if response.clicked() {
                    clicked = Some(index);
                }
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.add_space(6.0);
            }
        });

    if let Some(index) = clicked {
        app.select_favorite(index);
    }
}

fn settings_sidebar(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    ui.label(
        RichText::new("CONFIGURATION")
            .size(10.5)
            .strong()
            .color(p.muted),
    );
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.label(
                RichText::new(
                    app.config_file
                        .path
                        .parent()
                        .map(|path| path.display().to_string())
                        .unwrap_or_default(),
                )
                .size(10.5)
                .monospace()
                .color(p.muted),
            );
            ui.add_space(8.0);
            if ui
                .add_sized(
                    [ui.available_width(), 30.0],
                    secondary_button("Open folder", p),
                )
                .clicked()
            {
                app.open_config_folder();
            }
            ui.add_space(4.0);
            if ui
                .add_sized(
                    [ui.available_width(), 30.0],
                    secondary_button("Edit config", p),
                )
                .clicked()
            {
                app.open_config_file();
            }
            ui.add_space(4.0);
            if ui
                .add_sized([ui.available_width(), 30.0], secondary_button("Reload", p))
                .clicked()
            {
                app.reload_config();
            }
        });

    ui.add_space(10.0);
    if app.dirty {
        ui.label(
            RichText::new("Unsaved changes. Press Save or Ctrl+S.")
                .size(11.0)
                .color(p.warning),
        );
    }
    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
        if ui
            .add_sized([ui.available_width(), 32.0], secondary_button("About", p))
            .clicked()
        {
            app.show_about = true;
        }
    });
}

fn central_panel(app: &mut BorderlessApp, root: &mut Ui, p: &Palette) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::same(22)))
        .show(root, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| match app.tab {
                    Tab::Library => library_main(app, ui, p),
                    Tab::Windows => windows_main(app, ui, p),
                    Tab::Profiles => favorites_main(app, ui, p),
                    Tab::Settings => settings_main(app, ui, p),
                });
        });
}

fn windows_main(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    let Some(window) = app.selected_info().cloned() else {
        empty_state(
            ui,
            p,
            "Select a window",
            "Pick a running game or application from the left. RustBorderless will remove its frame and fit it to the monitor.",
            "Refresh windows",
            || app.refresh_windows(),
        );
        return;
    };

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(&window.title)
                    .size(25.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(format!(
                    "{}  |  PID {}  |  monitor {}x{}",
                    window.process, window.pid, window.monitor.w, window.monitor.h
                ))
                .size(12.0)
                .color(p.muted),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if app.snapshots.contains_key(&window.key()) {
                pill(ui, "MANAGED", p.success);
            }
            if window.topmost {
                pill(ui, "TOPMOST", p.topmost);
            }
            if window.borderless {
                pill(ui, "BORDERLESS", p.success);
            }
            if app.taskbar.is_hidden() {
                pill(ui, "NO TASKBAR", p.warning);
            }
            if app.cursor.is_hidden() {
                pill(ui, "NO CURSOR", p.warning);
            }
        });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Window area",
            "Choose the monitor and the exact area the game should occupy.",
        );
        ui.add_space(8.0);
        area_editor(ui, p, &mut app.edit.area, "window");
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Options",
            "Apply behavior and system effects with the window layout.",
        );
        ui.add_space(8.0);
        egui::Grid::new("layout_grid")
            .num_columns(2)
            .spacing([28.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Behavior").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    ui.add(egui::Checkbox::new(&mut app.edit.topmost, "Always on top"))
                        .on_hover_text("Use HWND_TOPMOST so the window covers the taskbar.");
                    ui.add(egui::Checkbox::new(
                        &mut app.edit.remove_menu,
                        "Remove menus",
                    ))
                    .on_hover_text("Menus are destroyed and cannot be restored.");
                });
                ui.end_row();

                ui.label(RichText::new("System").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    ui.add(egui::Checkbox::new(
                        &mut app.edit.hide_taskbar,
                        "Hide taskbar",
                    ))
                    .on_hover_text(
                        "Hide the Windows taskbar until the window is restored or the app exits.",
                    );
                    ui.add(egui::Checkbox::new(
                        &mut app.edit.hide_cursor,
                        "Hide cursor",
                    ))
                    .on_hover_text(
                        "Hide the system cursor until the window is restored or the app exits.",
                    );
                    ui.add(egui::Checkbox::new(
                        &mut app.edit.mute_background,
                        "Mute in background",
                    ))
                    .on_hover_text("Mute the process while it is not the foreground window.");
                });
                ui.end_row();

                ui.label(RichText::new("Compatibility").size(12.0).color(p.muted));
                ui.add(egui::Checkbox::new(
                    &mut app.edit.strip_extra_styles,
                    "Strip extra window styles",
                ))
                .on_hover_text("Remove 3D edges, tool-window bits, layering, and similar borders.");
                ui.end_row();
            });

        if app.edit.remove_menu {
            ui.add_space(6.0);
            ui.label(
                RichText::new("Removing menus is permanent for this window session.")
                    .size(11.0)
                    .color(p.warning),
            );
        }
        if app.edit.hide_taskbar || app.edit.hide_cursor {
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "System effects are restored when the window is restored or RustBorderless exits.",
                )
                .size(11.0)
                .color(p.muted),
            );
        }
        if app
            .edit
            .area
            .as_ref()
            .is_some_and(WindowArea::is_full_monitor)
        {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Fill mode uses the whole {}x{} monitor.",
                    window.monitor.w, window.monitor.h
                ))
                .size(11.0)
                .color(p.muted),
            );
        }

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if ui
                .add(primary_button("Apply borderless", p))
                .on_hover_text("Remove the frame, resize, center, and apply topmost")
                .clicked()
            {
                app.apply_selected();
            }
            if ui
                .add(secondary_button("Re-apply", p))
                .on_hover_text("Re-apply the area if the game reset its window")
                .clicked()
            {
                app.reapply_selected();
            }
            let can_restore = app.snapshots.contains_key(&window.key());
            if ui
                .add_enabled(can_restore, secondary_button("Restore", p))
                .on_hover_text("Restore the original style and position")
                .clicked()
            {
                app.restore_selected();
            }
            if ui
                .add(ghost_button("Restore all", p))
                .on_hover_text("Restore every window managed in this session")
                .clicked()
            {
                app.restore_all();
            }
            let has_matching_profile = app.matching_profile(&window).is_some();
            if has_matching_profile
                && ui
                    .add(secondary_button("Restore & disable profile", p))
                    .on_hover_text(
                        "Restore this window and stop its profile from auto-applying again",
                    )
                    .clicked()
            {
                app.stop_managing_selected();
            }
            if ui
                .add(secondary_button(
                    if window.topmost {
                        "Unpin"
                    } else {
                        "Pin on top"
                    },
                    p,
                ))
                .on_hover_text("Toggle HWND_TOPMOST immediately")
                .clicked()
            {
                app.toggle_topmost(window.key(), !window.topmost);
            }
            if ui
                .add(ghost_button("Refresh details", p))
                .on_hover_text("Re-read this window's state")
                .clicked()
            {
                app.refresh_windows();
            }
        });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Profile",
            "Save this window as a reusable profile. Profiles can auto-apply.",
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.favorite_name)
                    .hint_text("Profile name")
                    .desired_width(260.0),
            );
            if ui
                .add(secondary_button("Save as profile", p))
                .on_hover_text("Store the current layout as a reusable preset")
                .clicked()
            {
                app.save_current_as_favorite();
            }
        });
    });

    ui.add_space(14.0);
    activity_card(app, ui, p);
}

fn favorites_main(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    if app.favorite_draft.is_none() {
        empty_state(
            ui,
            p,
            "No profile selected",
            "Select a profile on the left or create one from the current window.",
            "New profile",
            || app.new_favorite(),
        );
        return;
    }

    let mut save = false;
    let mut delete = false;
    let mut apply = false;

    if let Some(draft) = app.favorite_draft.as_mut() {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if draft.name.is_empty() {
                        "Profile"
                    } else {
                        &draft.name
                    })
                    .size(25.0)
                    .strong()
                    .color(p.text),
                );
                ui.label(
                    RichText::new(
                        "Match by executable path, process name, title, or a combination.",
                    )
                    .size(12.0)
                    .color(p.muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(danger_button("Delete", p)).clicked() {
                    delete = true;
                }
            });
        });

        ui.add_space(14.0);

        card(ui, p, |ui| {
            section_header(
                ui,
                p,
                "Identity",
                "The process name is matched case-insensitively.",
            );
            ui.add_space(6.0);
            egui::Grid::new("favorite_identity")
                .num_columns(2)
                .spacing([24.0, 10.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Name").size(12.0).color(p.muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.name)
                            .hint_text("Visible in the profile list")
                            .desired_width(320.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Process").size(12.0).color(p.muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.process)
                            .hint_text("example.exe")
                            .desired_width(320.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Title contains").size(12.0).color(p.muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.title)
                            .hint_text("Optional title substring")
                            .desired_width(320.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Executable path").size(12.0).color(p.muted));
                    let mut path = draft.exe_path.clone().unwrap_or_default();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut path)
                                .hint_text(r"Optional: C:\Games\Game\Game.exe")
                                .desired_width(320.0),
                        )
                        .changed()
                    {
                        draft.exe_path = (!path.trim().is_empty()).then_some(path);
                    }
                    ui.end_row();
                });
            if draft.process.trim().is_empty()
                && draft.title.trim().is_empty()
                && draft.exe_path.as_deref().unwrap_or("").trim().is_empty()
            {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Set a path, process, or title filter, otherwise this profile never matches.",
                    )
                    .size(11.0)
                    .color(p.warning),
                );
            }
        });

        ui.add_space(14.0);

        card(ui, p, |ui| {
            section_header(
                ui,
                p,
                "Window area",
                "The monitor and rectangle applied when this profile matches.",
            );
            ui.add_space(8.0);
            area_editor(ui, p, &mut draft.area, "profile");
        });

        ui.add_space(14.0);

        card(ui, p, |ui| {
            section_header(
                ui,
                p,
                "Options",
                "These settings are applied when the profile matches.",
            );
            ui.add_space(8.0);
            egui::Grid::new("favorite_layout")
                .num_columns(2)
                .spacing([28.0, 10.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Behavior").size(12.0).color(p.muted));
                    ui.horizontal(|ui| {
                        ui.add(egui::Checkbox::new(&mut draft.topmost, "Always on top"));
                        ui.add(egui::Checkbox::new(&mut draft.remove_menu, "Remove menus"));
                    });
                    ui.end_row();

                    ui.label(RichText::new("System").size(12.0).color(p.muted));
                    ui.horizontal(|ui| {
                        ui.add(egui::Checkbox::new(&mut draft.hide_taskbar, "Hide taskbar"));
                        ui.add(egui::Checkbox::new(&mut draft.hide_cursor, "Hide cursor"));
                        ui.add(egui::Checkbox::new(
                            &mut draft.mute_background,
                            "Mute in background",
                        ));
                    });
                    ui.end_row();

                    ui.label(RichText::new("Options").size(12.0).color(p.muted));
                    ui.horizontal(|ui| {
                        ui.add(egui::Checkbox::new(
                            &mut draft.strip_extra_styles,
                            "Strip extra styles",
                        ));
                        ui.add(egui::Checkbox::new(&mut draft.enabled, "Enabled"));
                    });
                    ui.end_row();
                });
        });

        ui.add_space(14.0);

        ui.horizontal(|ui| {
            if ui.add(primary_button("Save profile", p)).clicked() {
                save = true;
            }
            if ui
                .add_enabled(
                    app.selected_window.is_some() && app.selected_favorite.is_some(),
                    secondary_button("Apply to selected window", p),
                )
                .clicked()
            {
                apply = true;
            }
        });
    }

    if save {
        app.save_favorite_draft();
    }
    if apply {
        if let Some(index) = app.selected_favorite {
            app.apply_favorite_to_selected(index);
        }
    }
    if delete {
        if let Some(index) = app.selected_favorite {
            app.delete_favorite(index);
        } else {
            app.favorite_draft = None;
        }
    }
}

fn settings_main(app: &mut BorderlessApp, ui: &mut Ui, p: &Palette) {
    ui.label(RichText::new("Settings").size(25.0).strong().color(p.text));
    ui.label(
        RichText::new("Tune the window engine, defaults, hotkeys, and config file.")
            .size(12.0)
            .color(p.muted),
    );
    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(ui, p, "General", "Appearance and refresh behavior.");
        ui.add_space(8.0);
        egui::Grid::new("general_settings")
            .num_columns(2)
            .spacing([28.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Theme").size(12.0).color(p.muted));
                let mut theme = app.config_file.config.general.theme;
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(theme.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut theme, Theme::Dark, "Dark");
                        ui.selectable_value(&mut theme, Theme::Light, "Light");
                    });
                if theme != app.config_file.config.general.theme {
                    app.config_file.config.general.theme = theme;
                    app.mark_dirty();
                }
                ui.end_row();

                ui.label(RichText::new("Refresh").size(12.0).color(p.muted));
                let mut refresh = app.config_file.config.general.refresh_ms;
                if ui
                    .add(
                        egui::DragValue::new(&mut refresh)
                            .range(400..=10_000)
                            .speed(50.0)
                            .suffix(" ms"),
                    )
                    .changed()
                {
                    app.config_file.config.general.refresh_ms = refresh;
                    app.mark_dirty();
                }
                ui.end_row();

                ui.label(RichText::new("Automation").size(12.0).color(p.muted));
                ui.vertical(|ui| {
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.general.auto_apply,
                            "Auto-apply matching profiles",
                        ))
                        .changed()
                    {
                        app.auto_applied.clear();
                        app.mark_dirty();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.general.confirm_restore,
                            "Confirm before restoring",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                });
                ui.end_row();

                ui.label(RichText::new("Startup").size(12.0).color(p.muted));
                ui.vertical(|ui| {
                    let mut changed = false;
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.general.start_with_windows,
                            "Start with Windows",
                        ))
                        .changed()
                    {
                        changed = true;
                        app.mark_dirty();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.general.start_minimized,
                            "Start hidden in tray",
                        ))
                        .on_hover_text("Used when RustBorderless is started by Windows")
                        .changed()
                    {
                        changed = true;
                        app.mark_dirty();
                    }
                    if changed {
                        app.apply_startup_settings();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.general.close_to_tray,
                            "Close button hides to tray",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                });
                ui.end_row();
            });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Default layout",
            "Used for new windows and the global toggle hotkey.",
        );
        ui.add_space(8.0);
        area_editor(ui, p, &mut app.config_file.config.defaults.area, "defaults");
        ui.add_space(8.0);
        egui::Grid::new("default_layout")
            .num_columns(2)
            .spacing([28.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Behavior").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.defaults.topmost,
                            "Always on top",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.defaults.remove_menu,
                            "Remove menus",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                });
                ui.end_row();

                ui.label(RichText::new("System").size(12.0).color(p.muted));
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.defaults.hide_taskbar,
                            "Hide taskbar",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.defaults.hide_cursor,
                            "Hide cursor",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                    if ui
                        .add(egui::Checkbox::new(
                            &mut app.config_file.config.defaults.mute_background,
                            "Mute in background",
                        ))
                        .changed()
                    {
                        app.mark_dirty();
                    }
                });
                ui.end_row();

                ui.label(RichText::new("Compatibility").size(12.0).color(p.muted));
                if ui
                    .add(egui::Checkbox::new(
                        &mut app.config_file.config.defaults.strip_extra_styles,
                        "Strip extra window styles",
                    ))
                    .changed()
                {
                    app.mark_dirty();
                }
                ui.end_row();
            });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Hotkeys",
            "Global shortcuts work while another game has focus.",
        );
        ui.add_space(8.0);
        egui::Grid::new("hotkey_settings")
            .num_columns(2)
            .spacing([28.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Enabled").size(12.0).color(p.muted));
                if ui
                    .add(egui::Checkbox::new(
                        &mut app.config_file.config.hotkeys.enabled,
                        "Register global hotkeys",
                    ))
                    .changed()
                {
                    app.mark_dirty();
                }
                ui.end_row();

                ui.label(RichText::new("Toggle").size(12.0).color(p.muted));
                if ui
                    .add(
                        egui::TextEdit::singleline(
                            &mut app.config_file.config.hotkeys.toggle_foreground,
                        )
                        .desired_width(240.0),
                    )
                    .changed()
                {
                    app.mark_dirty();
                }
                ui.end_row();

                ui.label(RichText::new("Restore").size(12.0).color(p.muted));
                if ui
                    .add(
                        egui::TextEdit::singleline(
                            &mut app.config_file.config.hotkeys.restore_foreground,
                        )
                        .desired_width(240.0),
                    )
                    .changed()
                {
                    app.mark_dirty();
                }
                ui.end_row();
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(secondary_button("Apply hotkeys", p)).clicked() {
                app.restart_hotkeys();
            }
            ui.label(
                RichText::new("Press Save to persist. Use Ctrl+Alt+B / R by default.")
                    .size(11.0)
                    .color(p.muted),
            );
        });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Diagnostics",
            "The log is written to disk and survives restarts.",
        );
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(BorderlessApp::log_path().display().to_string())
                    .size(10.5)
                    .monospace()
                    .color(p.muted),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(secondary_button("Open log", p)).clicked() {
                app.open_log();
            }
            if ui.add(secondary_button("Copy diagnostics", p)).clicked() {
                ui.ctx().copy_text(app.diagnostics());
            }
        });
    });

    ui.add_space(14.0);

    card(ui, p, |ui| {
        section_header(ui, p, "Configuration", "The file is plain TOML.");
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(app.config_file.path.display().to_string())
                    .size(11.0)
                    .monospace()
                    .color(p.muted),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(primary_button("Save config", p)).clicked() {
                app.save_config();
            }
            if ui.add(secondary_button("Reload", p)).clicked() {
                app.reload_config();
            }
            if ui.add(secondary_button("Open folder", p)).clicked() {
                app.open_config_folder();
            }
            if ui.add(secondary_button("Edit config", p)).clicked() {
                app.open_config_file();
            }
        });
        ui.add_space(8.0);
        if ui.add(danger_button("Reset to template", p)).clicked() {
            app.pending_reset = true;
        }
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new(format!(
            "RustBorderless {}  |  GPL-2.0-or-later  |  Built with Rust and egui",
            env!("CARGO_PKG_VERSION")
        ))
        .size(10.5)
        .color(p.muted),
    );
}

fn activity_card(app: &BorderlessApp, ui: &mut Ui, p: &Palette) {
    card(ui, p, |ui| {
        section_header(
            ui,
            p,
            "Activity",
            "The most recent actions in this session.",
        );
        ui.add_space(4.0);
        if app.log.is_empty() {
            ui.label(RichText::new("No actions yet.").size(11.5).color(p.muted));
            return;
        }
        for entry in app.log.iter().take(5) {
            ui.horizontal(|ui| {
                let color = status_color(entry.kind, p);
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, color);
                ui.label(
                    RichText::new(truncate(&entry.message, 92))
                        .size(11.0)
                        .color(if entry.kind == StatusKind::Error {
                            p.danger
                        } else {
                            p.muted
                        }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}s", entry.at.elapsed().as_secs()))
                            .size(10.0)
                            .color(p.muted),
                    );
                });
            });
        }
    });
}

fn area_editor(ui: &mut Ui, p: &Palette, area: &mut Option<WindowArea>, id_salt: &str) {
    let monitors = win::monitors();
    if monitors.is_empty() {
        ui.label(
            RichText::new("No monitors found.")
                .size(11.5)
                .color(p.danger),
        );
        return;
    }

    if area.is_none() {
        *area = Some(WindowArea {
            monitor: monitors
                .iter()
                .find(|monitor| monitor.primary)
                .map(|monitor| monitor.index)
                .unwrap_or(0),
            device: monitors
                .iter()
                .find(|monitor| monitor.primary)
                .or_else(|| monitors.first())
                .map(|monitor| monitor.device.clone())
                .unwrap_or_default(),
            ..WindowArea::default()
        });
    }
    let Some(area) = area.as_mut() else {
        return;
    };

    let mut selected = monitors
        .iter()
        .position(|monitor| {
            !area.device.is_empty() && monitor.device.eq_ignore_ascii_case(&area.device)
        })
        .unwrap_or_else(|| area.monitor.min(monitors.len() - 1));
    let mut monitor = monitors[selected].clone();
    if area.monitor != monitor.index || area.device != monitor.device {
        area.monitor = monitor.index;
        area.device = monitor.device.clone();
    }

    ui.horizontal(|ui| {
        ui.label(RichText::new("Monitor").size(12.0).color(p.muted));
        let previous = selected;
        egui::ComboBox::from_id_salt(format!("area_monitor_{id_salt}"))
            .selected_text(format!(
                "Display {}  |  {}x{}",
                selected + 1,
                monitor.rect.w,
                monitor.rect.h
            ))
            .show_ui(ui, |ui| {
                for (index, candidate) in monitors.iter().enumerate() {
                    ui.selectable_value(
                        &mut selected,
                        index,
                        format!(
                            "Display {}  |  {}x{} at {},{}",
                            index + 1,
                            candidate.rect.w,
                            candidate.rect.h,
                            candidate.rect.x,
                            candidate.rect.y
                        ),
                    );
                }
            });
        if selected != previous {
            monitor = monitors[selected].clone();
            area.monitor = monitor.index;
            area.device = monitor.device.clone();
            area.clamp_to(monitor.rect.w, monitor.rect.h);
        }
    });

    let lock_id = ui.scope_id().with(("area_lock", id_salt));
    ui.horizontal(|ui| {
        if ui.add(ghost_button("Full monitor", p)).clicked() {
            area.x = 0;
            area.y = 0;
            area.width = 0;
            area.height = 0;
        }
        if ui.add(ghost_button("Center 16:9", p)).clicked() {
            let mut width = monitor.rect.w;
            let mut height = (width * 9 / 16).max(1);
            if height > monitor.rect.h {
                height = monitor.rect.h;
                width = (height * 16 / 9).max(1);
            }
            area.width = width as u32;
            area.height = height as u32;
            area.x = (monitor.rect.w - width) / 2;
            area.y = (monitor.rect.h - height) / 2;
        }
        if ui.add(ghost_button("Left half", p)).clicked() {
            area.x = 0;
            area.y = 0;
            area.width = (monitor.rect.w / 2).max(1) as u32;
            area.height = monitor.rect.h.max(1) as u32;
        }
        if ui.add(ghost_button("Right half", p)).clicked() {
            area.x = monitor.rect.w / 2;
            area.y = 0;
            area.width = (monitor.rect.w - monitor.rect.w / 2).max(1) as u32;
            area.height = monitor.rect.h.max(1) as u32;
        }
        let mut lock = ui
            .data(|data| data.get_temp::<bool>(lock_id))
            .unwrap_or(false);
        if ui
            .add(egui::Checkbox::new(&mut lock, "16:9 lock"))
            .on_hover_text("Keep a 16:9 ratio while resizing a custom area")
            .changed()
        {
            ui.data_mut(|data| data.insert_temp(lock_id, lock));
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("X").size(11.5).color(p.muted));
        ui.add(
            egui::DragValue::new(&mut area.x)
                .range(0..=monitor.rect.w.max(1))
                .speed(4.0),
        );
        ui.label(RichText::new("Y").size(11.5).color(p.muted));
        ui.add(
            egui::DragValue::new(&mut area.y)
                .range(0..=monitor.rect.h.max(1))
                .speed(4.0),
        );
        ui.label(RichText::new("W").size(11.5).color(p.muted));
        ui.add(
            egui::DragValue::new(&mut area.width)
                .range(0..=monitor.rect.w.max(1) as u32)
                .speed(4.0),
        );
        ui.label(RichText::new("H").size(11.5).color(p.muted));
        ui.add(
            egui::DragValue::new(&mut area.height)
                .range(0..=monitor.rect.h.max(1) as u32)
                .speed(4.0),
        );
        ui.label(
            RichText::new(if area.is_full_monitor() {
                "full"
            } else {
                "custom"
            })
            .size(10.5)
            .color(p.muted),
        );
    });
    area.clamp_to(monitor.rect.w, monitor.rect.h);

    let (canvas, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 172.0),
        Sense::click_and_drag(),
    );
    let painter = ui.painter();
    painter.rect_filled(canvas, CornerRadius::same(10), p.input);
    let available = canvas.shrink(14.0);
    let scale = (available.width() / monitor.rect.w.max(1) as f32)
        .min(available.height() / monitor.rect.h.max(1) as f32)
        .max(0.01);
    let screen = egui::Rect::from_center_size(
        available.center(),
        Vec2::new(monitor.rect.w as f32 * scale, monitor.rect.h as f32 * scale),
    );
    painter.rect_filled(screen, CornerRadius::same(6), p.panel);
    painter.rect_stroke(
        screen,
        CornerRadius::same(6),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let work = egui::Rect::from_min_size(
        screen.min
            + Vec2::new(
                (monitor.work.x - monitor.rect.x) as f32 * scale,
                (monitor.work.y - monitor.rect.y) as f32 * scale,
            ),
        Vec2::new(monitor.work.w as f32 * scale, monitor.work.h as f32 * scale),
    );
    painter.rect_stroke(
        work,
        CornerRadius::same(4),
        Stroke::new(1.0, p.muted.gamma_multiply(0.45)),
        StrokeKind::Inside,
    );

    let lock = ui
        .data(|data| data.get_temp::<bool>(lock_id))
        .unwrap_or(false);
    let handle_id = ui.scope_id().with(("area_drag_handle", id_salt));
    let mut area_rect = visual_area_rect(area, screen, scale);
    if response.hovered() && ui.input(|input| input.pointer.any_pressed()) {
        let handle = ui
            .input(|input| input.pointer.press_origin())
            .and_then(|position| hit_area_handle(area_rect, position, 12.0))
            .filter(|_| !area.is_full_monitor());
        ui.data_mut(|data| data.insert_temp(handle_id, handle));
    }
    let active_handle = ui
        .data(|data| data.get_temp::<Option<usize>>(handle_id))
        .flatten();
    if response.dragged() && !area.is_full_monitor() {
        let delta = ui.input(|input| input.pointer.delta());
        if let Some(handle) = active_handle {
            resize_area(
                area,
                handle,
                delta.x / scale,
                delta.y / scale,
                lock,
                monitor.rect.w,
                monitor.rect.h,
            );
        } else {
            area.x = (area.x as f32 + delta.x / scale) as i32;
            area.y = (area.y as f32 + delta.y / scale) as i32;
        }
        area.clamp_to(monitor.rect.w, monitor.rect.h);
        area_rect = visual_area_rect(area, screen, scale);
    }
    if response.drag_stopped() {
        ui.data_mut(|data| data.insert_temp(handle_id, None::<usize>));
    }

    painter.rect_filled(
        area_rect,
        CornerRadius::same(4),
        p.accent.gamma_multiply(0.24),
    );
    painter.rect_stroke(
        area_rect,
        CornerRadius::same(4),
        Stroke::new(1.5, p.accent),
        StrokeKind::Inside,
    );
    painter.text(
        area_rect.center(),
        Align2::CENTER_CENTER,
        if area.is_full_monitor() {
            format!("{}x{}", monitor.rect.w, monitor.rect.h)
        } else {
            format!("{}x{}", area.width, area.height)
        },
        FontId::proportional(10.0),
        p.accent,
    );
    painter.text(
        screen.left_top() + Vec2::new(7.0, 5.0),
        Align2::LEFT_TOP,
        format!("Display {}", selected + 1),
        FontId::proportional(9.5),
        p.muted,
    );
    if !area.is_full_monitor() {
        for point in area_handle_points(area_rect) {
            let handle = egui::Rect::from_center_size(point, Vec2::splat(7.0));
            painter.rect_filled(handle, CornerRadius::same(2), p.accent);
            painter.rect_stroke(
                handle,
                CornerRadius::same(2),
                Stroke::new(1.0, p.card),
                StrokeKind::Inside,
            );
        }
        let pointer = ui.input(|input| input.pointer.hover_pos());
        if let Some(pointer) = pointer {
            if let Some(handle) = hit_area_handle(area_rect, pointer, 12.0) {
                ui.ctx().set_cursor_icon(handle_cursor(handle));
            } else if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
    } else if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
    }
}

fn visual_area_rect(area: &WindowArea, screen: egui::Rect, scale: f32) -> egui::Rect {
    if area.is_full_monitor() {
        screen
    } else {
        egui::Rect::from_min_size(
            screen.min + Vec2::new(area.x as f32 * scale, area.y as f32 * scale),
            Vec2::new(
                (area.width as f32 * scale).max(4.0),
                (area.height as f32 * scale).max(4.0),
            ),
        )
    }
}

fn area_handle_points(rect: egui::Rect) -> [egui::Pos2; 8] {
    let left = rect.left();
    let right = rect.right();
    let top = rect.top();
    let bottom = rect.bottom();
    let center = rect.center();
    [
        egui::pos2(left, top),
        egui::pos2(center.x, top),
        egui::pos2(right, top),
        egui::pos2(right, center.y),
        egui::pos2(right, bottom),
        egui::pos2(center.x, bottom),
        egui::pos2(left, bottom),
        egui::pos2(left, center.y),
    ]
}

fn hit_area_handle(rect: egui::Rect, position: egui::Pos2, tolerance: f32) -> Option<usize> {
    area_handle_points(rect)
        .iter()
        .position(|point| point.distance(position) <= tolerance)
}

fn handle_cursor(handle: usize) -> egui::CursorIcon {
    match handle {
        0 | 4 => egui::CursorIcon::ResizeNwSe,
        2 | 6 => egui::CursorIcon::ResizeNeSw,
        1 | 5 => egui::CursorIcon::ResizeVertical,
        _ => egui::CursorIcon::ResizeHorizontal,
    }
}

fn resize_area(
    area: &mut WindowArea,
    handle: usize,
    delta_x: f32,
    delta_y: f32,
    lock: bool,
    monitor_width: i32,
    monitor_height: i32,
) {
    let mut left = area.x as f32;
    let mut top = area.y as f32;
    let mut right = left + area.width as f32;
    let mut bottom = top + area.height as f32;

    if matches!(handle, 0 | 6 | 7) {
        left += delta_x;
    }
    if matches!(handle, 2..=4) {
        right += delta_x;
    }
    if matches!(handle, 0..=2) {
        top += delta_y;
    }
    if matches!(handle, 4..=6) {
        bottom += delta_y;
    }

    if left > right - 16.0 {
        if matches!(handle, 0 | 6 | 7) {
            left = right - 16.0;
        } else {
            right = left + 16.0;
        }
    }
    if top > bottom - 16.0 {
        if matches!(handle, 0..=2) {
            top = bottom - 16.0;
        } else {
            bottom = top + 16.0;
        }
    }

    if lock {
        let anchor_left = matches!(handle, 2..=4);
        let anchor_top = matches!(handle, 4..=6);
        if matches!(handle, 0 | 2 | 4 | 6) {
            if delta_x.abs() >= delta_y.abs() {
                let height = (right - left).max(16.0) * 9.0 / 16.0;
                if anchor_top {
                    bottom = top + height;
                } else {
                    top = bottom - height;
                }
            } else {
                let width = (bottom - top).max(16.0) * 16.0 / 9.0;
                if anchor_left {
                    right = left + width;
                } else {
                    left = right - width;
                }
            }
        } else if matches!(handle, 1 | 5) {
            let width = (bottom - top).max(16.0) * 16.0 / 9.0;
            let center = (left + right) / 2.0;
            left = center - width / 2.0;
            right = center + width / 2.0;
        } else {
            let height = (right - left).max(16.0) * 9.0 / 16.0;
            let center = (top + bottom) / 2.0;
            top = center - height / 2.0;
            bottom = center + height / 2.0;
        }
    }

    left = left.clamp(0.0, monitor_width.max(16) as f32);
    top = top.clamp(0.0, monitor_height.max(16) as f32);
    right = right.clamp(left + 16.0, monitor_width.max(16) as f32);
    bottom = bottom.clamp(top + 16.0, monitor_height.max(16) as f32);
    area.x = left.round() as i32;
    area.y = top.round() as i32;
    area.width = (right - left).round().max(16.0) as u32;
    area.height = (bottom - top).round().max(16.0) as u32;
    area.clamp_to(monitor_width, monitor_height);
    if lock {
        let target_height = area.width as f32 * 9.0 / 16.0;
        if target_height <= area.height as f32 {
            area.height = target_height.round().max(16.0) as u32;
        } else {
            area.width = (area.height as f32 * 16.0 / 9.0).round().max(16.0) as u32;
        }
        area.clamp_to(monitor_width, monitor_height);
    }
}

fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn section_header(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(16.0).strong().color(p.text));
    ui.label(RichText::new(subtitle).size(11.0).color(p.muted));
}

fn empty_state(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    body: &str,
    action: &str,
    add: impl FnOnce(),
) {
    ui.add_space(56.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(18), p.accent_soft);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "B",
            FontId::proportional(30.0),
            p.accent,
        );
        ui.add_space(18.0);
        ui.label(RichText::new(title).size(24.0).strong().color(p.text));
        ui.add_space(4.0);
        ui.label(RichText::new(body).size(12.5).color(p.muted));
        ui.add_space(16.0);
        if ui.add(primary_button(action, p)).clicked() {
            add();
        }
    });
}

fn empty_hint(ui: &mut Ui, p: &Palette, title: &str, body: &str) {
    ui.add_space(18.0);
    egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(12.5).strong().color(p.text));
            ui.label(RichText::new(body).size(11.0).color(p.muted));
        });
}

fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.14))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(9.0).strong().color(color));
        });
}

fn primary_button(text: &str, p: &Palette) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text)
            .size(13.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(p.accent)
    .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
    .corner_radius(CornerRadius::same(8))
    .min_size(Vec2::new(132.0, 32.0))
}

fn secondary_button(text: &str, p: &Palette) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(12.5).color(p.text))
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(80.0, 30.0))
}

fn ghost_button(text: &str, p: &Palette) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(11.5).color(p.accent))
        .frame(false)
        .corner_radius(CornerRadius::same(7))
}

fn danger_button(text: &str, p: &Palette) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(12.0).color(p.danger))
        .fill(p.danger.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, p.danger.gamma_multiply(0.5)))
        .corner_radius(CornerRadius::same(8))
}

fn status_color(kind: StatusKind, p: &Palette) -> Color32 {
    match kind {
        StatusKind::Info => p.muted,
        StatusKind::Success => p.success,
        StatusKind::Warning => p.warning,
        StatusKind::Error => p.danger,
    }
}

fn truncate(text: &str, max: usize) -> String {
    let mut chars = text.chars();
    let mut output = String::new();
    for _ in 0..max {
        match chars.next() {
            Some(ch) => output.push(ch),
            None => return output,
        }
    }
    if chars.next().is_some() {
        output.push_str("...");
    }
    output
}

fn modals(app: &mut BorderlessApp, ctx: &egui::Context, p: &Palette) {
    if let Some(key) = app.pending_restore {
        let title = app
            .windows
            .iter()
            .find(|window| window.key() == key)
            .map(|window| window.title.clone())
            .unwrap_or_else(|| "this window".into());
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Restore window")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Restore '{title}' to its original style and position?"
                    ))
                    .size(13.0),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Any menus removed while borderless cannot be restored.")
                        .size(11.0)
                        .color(p.warning),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.add(primary_button("Restore", p)).clicked() {
                        confirm = true;
                    }
                    if ui.add(secondary_button("Cancel", p)).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            app.restore_key(key);
        } else if cancel || !open {
            app.pending_restore = None;
        }
    }

    if app.pending_reset {
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Reset configuration")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Reset config.toml to the template? This clears all profiles.")
                        .size(13.0),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.add(danger_button("Reset", p)).clicked() {
                        confirm = true;
                    }
                    if ui.add(secondary_button("Cancel", p)).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            app.reset_config();
        } else if cancel || !open {
            app.pending_reset = false;
        }
    }

    if app.show_add_game {
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let editing = app.manual_edit_index.is_some();
        egui::Window::new(if editing {
            "Edit manual game"
        } else {
            "Add manual game"
        })
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Use this for Epic, GOG, Xbox, or standalone games.")
                    .size(11.0)
                    .color(p.muted),
            );
            ui.add_space(8.0);
            egui::Grid::new("manual_game_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Name");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_draft.name)
                            .hint_text("Game name")
                            .desired_width(360.0),
                    );
                    ui.end_row();
                    ui.label("Executable");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_draft.executable)
                            .hint_text(r"C:\Games\Example\Example.exe")
                            .desired_width(360.0),
                    );
                    ui.end_row();
                    ui.label("Arguments");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_draft.args)
                            .hint_text("Optional launch arguments")
                            .desired_width(360.0),
                    );
                    ui.end_row();
                    ui.label("Install folder");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_draft.install_dir)
                            .hint_text("Optional; defaults to the executable folder")
                            .desired_width(360.0),
                    );
                    ui.end_row();
                    ui.label("Icon");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.manual_draft.icon)
                            .hint_text("Optional .ico/.png/.jpg path")
                            .desired_width(360.0),
                    );
                    ui.end_row();
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.add(primary_button("Save game", p)).clicked() {
                    save = true;
                }
                if ui.add(secondary_button("Cancel", p)).clicked() {
                    cancel = true;
                }
            });
        });
        if save {
            app.save_manual_game();
        } else if cancel || !open {
            app.show_add_game = false;
            app.manual_edit_index = None;
            app.manual_draft = crate::config::ManualGame::default();
        }
    }

    if app.show_about {
        let mut open = true;
        egui::Window::new("About RustBorderless")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("RustBorderless")
                        .size(22.0)
                        .strong()
                        .color(p.text),
                );
                ui.label(
                    RichText::new("A clean, fast borderless-window tool for Windows.")
                        .size(12.0)
                        .color(p.muted),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION")))
                        .size(11.0)
                        .color(p.muted),
                );
                ui.label(
                    RichText::new("Win32 window control | egui interface | TOML config")
                        .size(11.0)
                        .color(p.muted),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("GPL-2.0-or-later. Inspired by Borderless Gaming.")
                        .size(10.5)
                        .color(p.muted),
                );
            });
        if !open {
            app.show_about = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::resize_area;
    use crate::config::WindowArea;

    #[test]
    fn area_resize_keeps_16_9_lock() {
        let mut area = WindowArea {
            x: 100,
            y: 100,
            width: 1600,
            height: 900,
            ..WindowArea::default()
        };
        resize_area(&mut area, 4, 160.0, 0.0, true, 5120, 1440);
        assert_eq!(area.width, 1760);
        assert_eq!(area.height, 990);
        assert_eq!(area.x, 100);
        assert_eq!(area.y, 100);
    }

    #[test]
    fn area_resize_lock_stays_16_9_at_monitor_edge() {
        let mut area = WindowArea {
            x: 1280,
            y: 0,
            width: 2560,
            height: 1440,
            ..WindowArea::default()
        };
        resize_area(&mut area, 4, 600.0, 0.0, true, 5120, 1440);
        assert_eq!(area.width, 2560);
        assert_eq!(area.height, 1440);
        assert_eq!(area.width * 9, area.height * 16);
    }

    #[test]
    fn area_resize_clamps_to_monitor() {
        let mut area = WindowArea {
            x: 0,
            y: 0,
            width: 600,
            height: 400,
            ..WindowArea::default()
        };
        resize_area(&mut area, 4, 10_000.0, 10_000.0, false, 5120, 1440);
        assert!(area.x >= 0);
        assert!(area.y >= 0);
        assert!(area.x + area.width as i32 <= 5120);
        assert!(area.y + area.height as i32 <= 1440);
    }
}
