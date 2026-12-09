use egui::Ui;
use officina_core::content;

use crate::icons;
use crate::state::AppState;
use crate::views::file_uri;

pub fn show(state: &mut AppState, ui: &mut Ui) {
    ui.heading(format!("{} Tracks", icons::nav(crate::state::Nav::Tracks)));
    ui.horizontal(|ui| {
        ui.label("Filter:");
        ui.text_edit_singleline(&mut state.track_filter);
        if ui.button(format!("{} Rescan", icons::RESCAN)).clicked() {
            state.trigger_scan();
        }
    });
    let filter = state.track_filter.to_lowercase();
    let entries = officina_core::content::track_entries(&state.tracks);
    let filtered: Vec<&content::TrackEntry> = entries
        .iter()
        .filter(|e| filter.is_empty() || e.search_text().contains(&filter))
        .collect();
    ui.label(format!("{} / {} layouts", filtered.len(), entries.len()));

    let mut uninstall_target: Option<std::path::PathBuf> = None;
    let mut disable_target: Option<(std::path::PathBuf, String)> = None;
    let mut enable_target: Option<String> = None;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for e in &filtered {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        if let Some(p) = &e.layout.preview {
                            ui.add(
                                egui::Image::new(egui::ImageSource::Uri(file_uri(p).into()))
                                    .fit_to_exact_size(egui::vec2(96.0, 64.0)),
                            );
                        } else {
                            let (rect, _) = ui
                                .allocate_exact_size(egui::vec2(96.0, 64.0), egui::Sense::hover());
                            ui.painter().rect_stroke(
                                rect,
                                4.0,
                                egui::Stroke::new(1.0_f32, egui::Color32::DARK_GRAY),
                                egui::StrokeKind::Outside,
                            );
                        }
                        if let Some(o) = &e.layout.outline {
                            ui.add(
                                egui::Image::new(egui::ImageSource::Uri(file_uri(o).into()))
                                    .fit_to_exact_size(egui::vec2(64.0, 64.0)),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(e.layout.name.to_string());
                            ui.small(format!(
                                "track: {}  layout: {:?}",
                                e.track_id, e.layout.layout_id
                            ));
                            if let Some(len) = &e.layout.length {
                                ui.small(format!("length: {len}"));
                            }
                            if let Some(pb) = e.layout.pitboxes {
                                ui.small(format!("pitboxes: {pb}"));
                            }
                            if let Some(c) = &e.layout.country {
                                ui.small(format!("country: {c}"));
                            }
                            if let Some(city) = &e.layout.city {
                                ui.small(format!("city: {city}"));
                            }
                            if !e.layout.tags.is_empty() {
                                ui.small(format!("tags: {}", e.layout.tags.join(", ")));
                            }
                            if let Some(d) = &e.layout.description
                                && !d.is_empty()
                            {
                                ui.small(d);
                            }
                            let t = state.tracks.iter().find(|t| t.id == e.track_id);
                            let ukey = format!(
                                "tracks:uninstall:{}:{}",
                                e.track_id,
                                e.layout.layout_id.as_deref().unwrap_or("")
                            );
                            let ulabel = if state.pending_confirm.as_deref() == Some(&ukey) {
                                "Confirm uninstall?"
                            } else {
                                "Uninstall track (to trash)"
                            };
                            if ui.button(ulabel).clicked()
                                && let Some(t) = t
                            {
                                if state.pending_confirm.as_deref() == Some(&ukey) {
                                    uninstall_target = Some(t.dir.clone());
                                    state.pending_confirm = None;
                                } else {
                                    state.pending_confirm = Some(ukey.clone());
                                }
                            }
                            let dkey = format!("tracks:disable:{}", e.track_id);
                            let dlabel = if state.pending_confirm.as_deref() == Some(&dkey) {
                                "Confirm disable?"
                            } else {
                                "Disable track"
                            };
                            if ui.button(dlabel).clicked() {
                                if state.pending_confirm.as_deref() == Some(&dkey) {
                                    if let Some(t) =
                                        state.tracks.iter().find(|t| t.id == e.track_id)
                                    {
                                        disable_target = Some((t.dir.clone(), e.track_id.clone()));
                                    }
                                    state.pending_confirm = None;
                                } else {
                                    state.pending_confirm = Some(dkey);
                                }
                            }
                        });
                    });
                });
            }
        });

    if let Some(p) = uninstall_target {
        state.trash_path(p, "Moved to trash.");
    }
    if let Some((dir, id)) = disable_target
        && let Some(root) = state.settings.ac_root()
    {
        let _ = dir;
        match officina_core::mods::disable(&root, "tracks", &id) {
            Ok(_) => {
                state.status = "Disabled.".into();
                state.trigger_scan();
            }
            Err(e) => state.status = format!("Disable failed: {e}"),
        }
    }
    // Disabled tracks section
    let ac_root = state.settings.ac_root();
    let disabled = ac_root
        .as_ref()
        .map(|r| officina_core::mods::list_disabled(r, "tracks"))
        .unwrap_or_default();
    if !disabled.is_empty() {
        ui.separator();
        ui.label(format!("Disabled tracks ({}):", disabled.len()));
        for id in &disabled {
            ui.horizontal(|ui| {
                ui.label(id);
                if ui.button("Enable").clicked() {
                    enable_target = Some(id.clone());
                }
            });
        }
    }
    if let Some(id) = enable_target
        && let Some(root) = state.settings.ac_root()
    {
        match officina_core::mods::enable(&root, "tracks", &id) {
            Ok(_) => {
                state.status = "Enabled.".into();
                state.trigger_scan();
            }
            Err(e) => state.status = format!("Enable failed: {e}"),
        }
    }
}
