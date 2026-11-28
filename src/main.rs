mod audio;
mod metedata;
mod ui;

use audio::{AudioCommand, spawn_audio_thread};
use metedata::TrackInfo;
use ratatui_image::picker::Picker;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};
use ui::App;

const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a", "aac"];

fn collect_tracks(path: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    if path.is_dir() {
        let mut tracks: Vec<PathBuf> = fs::read_dir(path)?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.is_file())
            .filter(|p| {
                p.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .collect();

        tracks.sort();

        if tracks.is_empty() {
            return Err("No supported audio files found in directory".into());
        }

        Ok(tracks)
    } else if path.is_file() {
        Ok(vec![path.to_path_buf()])
    } else {
        Err("Path does not exist".into())
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("Usage: cargo run -- <file_path>")?;
    let tracks = collect_tracks(Path::new(&path))?;
    let track_info = TrackInfo::from_path(&tracks[0])?;
    let (tx, audio_samples) = spawn_audio_thread();

    tx.send(AudioCommand::Play(tracks[0].clone()))?;

    let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    let mut terminal = ratatui::init();

    let mut ui = App::new(track_info, tracks, tx, audio_samples, picker);
    let app_result = ui.run(&mut terminal);

    ratatui::restore();

    app_result?;

    Ok(())
}
