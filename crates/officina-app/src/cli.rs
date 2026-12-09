use std::path::PathBuf;

use anyhow::{Context, Result};
use officina_core::{content, install, launch, paths, settings::Settings, validate};

fn load_settings() -> Settings {
    let (s, warning) = Settings::load();
    if let Some(w) = warning {
        eprintln!("warning: {w}");
    }
    s
}

fn load_progress(ac_root: &std::path::Path) -> officina_core::events::Progress {
    match officina_core::events::Progress::load(ac_root) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("warning: {e:#}");
            officina_core::events::Progress::default()
        }
    }
}

pub fn where_cmd() -> Result<()> {
    let s = load_settings();
    let ac_root = s.ac_root();
    println!(
        "AC root:        {}",
        ac_root
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<not found>".into())
    );
    if let Some(r) = &ac_root {
        println!(
            "compatdata:     {}",
            paths::compat_data_dir(r)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "<none>".into())
        );
        println!(
            "documents:      {}",
            paths::documents_ac_dir(r)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "<none>".into())
        );
        println!(
            "race.ini:       {}",
            paths::race_ini_path(r)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "<none>".into())
        );
    }
    let proton = s
        .proton
        .clone()
        .or_else(|| ac_root.as_ref().and_then(|r| launch::find_proton(r)));
    println!(
        "Proton:         {}",
        proton
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<not found>".into())
    );
    println!(
        "Steam roots:    {}",
        paths::steam_roots()
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

pub fn list_cmd(kind: &str) -> Result<()> {
    let s = load_settings();
    let ac_root = s.ac_root().context("Assetto Corsa install not found")?;
    match kind {
        "cars" => {
            let cars = content::scan_cars(&ac_root);
            println!("{} cars:", cars.len());
            for c in cars {
                println!("  {}  ({})  [{} skins]", c.id, c.name, c.skins.len());
            }
        }
        "tracks" => {
            let tracks = content::scan_tracks(&ac_root);
            println!("{} tracks:", tracks.len());
            for t in tracks {
                println!(
                    "  {}  ({})",
                    t.id,
                    t.layouts
                        .iter()
                        .map(|l| l.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        "weather" => {
            let weather = content::scan_weather(&ac_root);
            println!("{} weather:", weather.len());
            for w in weather {
                println!("  {}  ({})", w.id, w.name);
            }
        }
        "events" => {
            let catalog = officina_core::events::scan(&ac_root);
            let progress = load_progress(&ac_root);
            println!(
                "{} series / {} special events",
                catalog.series.len(),
                catalog.special.len()
            );
            for s in &catalog.series {
                println!(
                    "series {}  —  {}  [{}]",
                    s.id,
                    s.name,
                    if s.completed(&progress) {
                        "complete"
                    } else if s.unlocked(&progress) {
                        "unlocked"
                    } else {
                        "locked"
                    }
                );
            }
            for e in &catalog.special {
                let p = progress.get(&e.id);
                println!("special {}  —  {}  (medal {})", e.id, e.name, p.medal);
            }
            for err in &catalog.errors {
                eprintln!("error: {err}");
            }
        }
        other => anyhow::bail!(
            "unknown kind: {other} (expected 'cars', 'tracks', 'weather', or 'events')"
        ),
    }
    Ok(())
}

pub fn install_cmd(archive: PathBuf, force: bool) -> Result<()> {
    let s = load_settings();
    let ac_root = s.ac_root().context("Assetto Corsa install not found")?;
    let items = install::plan(&archive, &ac_root).context("planning install")?;
    println!("Planned {} item(s):", items.len());
    for it in &items {
        println!(
            "  {:?} {} -> {}  (exists: {})",
            it.kind,
            it.id,
            it.target.display(),
            it.exists
        );
    }
    let written = install::install_with_options(
        &archive,
        &items,
        install::InstallOptions {
            allow_overwrite: force,
            allow_root_overwrite: force,
        },
    )
    .context("installing")?;
    println!("Installed {} file(s).", written);
    Ok(())
}

pub fn install_tool_cmd(repo: &str) -> Result<()> {
    let s = load_settings();
    let ac_root = s.ac_root().context("Assetto Corsa install not found")?;
    let written =
        officina_core::install::install_tool(&ac_root, repo).context("installing tool")?;
    println!("Installed tool ({} file(s)).", written);
    Ok(())
}

pub fn check_cmd() -> Result<()> {
    let s = load_settings();
    let ac_root = s.ac_root().context("Assetto Corsa install not found")?;
    let issues = validate::check(&ac_root);
    if issues.is_empty() {
        println!("No issues found.");
    } else {
        let n = issues.len();
        println!("{n} issue(s):");
        for i in issues {
            println!("  [{}] {} — {}", i.kind, i.path.display(), i.message);
        }
        anyhow::bail!("{n} issue(s) found");
    }
    Ok(())
}

pub fn acd_unpack_cmd(file: PathBuf, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| file.with_file_name("data"));
    let n = officina_core::acd::unpack(&file, &out).context("unpacking")?;
    println!("unpacked {n} files to {}", out.display());
    Ok(())
}

pub fn acd_pack_cmd(dir: PathBuf, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| dir.with_file_name("data.acd"));
    let n = officina_core::acd::pack(&dir, &out).context("packing")?;
    println!("packed {n} files into {}", out.display());
    Ok(())
}
