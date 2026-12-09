//! Validation of installed AC content: missing files, layouts without an AI
//! line, and liveries that are likely to crash the game.

use std::path::{Path, PathBuf};

use crate::content::{load_track, scan_cars};

#[derive(Debug, Clone)]
pub struct Issue {
    pub kind: &'static str,
    pub path: PathBuf,
    pub message: String,
}

pub fn check(ac_root: &Path) -> Vec<Issue> {
    let mut issues = Vec::new();

    // Cars
    for car in scan_cars(ac_root) {
        let ui_car = car.dir.join("ui").join("ui_car.json");
        if !ui_car.is_file() {
            issues.push(Issue {
                kind: "car",
                path: car.dir.clone(),
                message: format!("missing ui_car.json ({})", car.id),
            });
        } else if let Some(err) = &car.ui_error {
            issues.push(Issue {
                kind: "car",
                path: car.dir.clone(),
                message: format!("invalid ui_car.json ({}): {}", car.id, err),
            });
        }
        if car.skins.is_empty() {
            issues.push(Issue {
                kind: "car",
                path: car.dir.clone(),
                message: format!("no skins ({})", car.id),
            });
        }
        for skin in &car.skins {
            let ui_skin = skin.dir.join("ui_skin.json");
            if !ui_skin.is_file() {
                issues.push(Issue {
                    kind: "livery",
                    path: skin.dir.clone(),
                    message: format!("missing ui_skin.json ({}/{})", car.id, skin.id),
                });
            }
            // A livery that crashes AC often has a livery.png but no preview,
            // or a missing car model reference. Check for preview presence as a
            // weak signal.
            if skin.preview.is_none() {
                issues.push(Issue {
                    kind: "livery",
                    path: skin.dir.clone(),
                    message: format!("missing preview image ({}/{})", car.id, skin.id),
                });
            }
        }
    }

    // Tracks. Iterate the folders directly: scan_tracks drops tracks with
    // no ui_track.json, which is exactly what we want to report here.
    let tracks_root = ac_root.join("content").join("tracks");
    if let Ok(entries) = std::fs::read_dir(&tracks_root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let track = load_track(&dir);
            if track.layouts.is_empty() {
                issues.push(Issue {
                    kind: "track",
                    path: dir.clone(),
                    message: format!("missing ui_track.json ({})", track.id),
                });
                continue;
            }
            for layout in &track.layouts {
                let layout_dir = match &layout.layout_id {
                    Some(id) => track.dir.join(id),
                    None => track.dir.clone(),
                };
                if !has_ai_line(&layout_dir) {
                    issues.push(Issue {
                        kind: "track",
                        path: layout_dir.clone(),
                        message: format!(
                            "layout without AI line: {}/{}",
                            track.id,
                            layout.layout_id.as_deref().unwrap_or("(default)")
                        ),
                    });
                }
            }
        }
    }

    // Missing content folders
    for sub in ["cars", "tracks"] {
        let d = ac_root.join("content").join(sub);
        if !d.is_dir() {
            issues.push(Issue {
                kind: "content",
                path: d.clone(),
                message: format!("missing content/{sub} folder"),
            });
        }
    }

    issues
}

/// AI lines live in the layout folder (`ai/`, `fast_lane.ai`) or, for
/// single-layout tracks, at the track root.
fn has_ai_line(layout_dir: &Path) -> bool {
    layout_dir.join("ai").is_dir()
        || layout_dir.join("fast_lane.ai").is_file()
        || layout_dir.join("models.ini").is_file()
}
