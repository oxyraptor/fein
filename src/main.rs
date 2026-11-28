mod audio;
mod metedata;
mod ui;

use audio::{AudioCommand, spawn_audio_thread};
use metedata::TrackInfo;
use ratatui::backend::TestBackend;
use ratatui_image::picker::Picker;
use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};
use ui::App;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("Usage: cargo run -- <file_path>")?;
    let track_info = TrackInfo::from_path(Path::new(&path))?;

    let tx = spawn_audio_thread();

    tx.send(AudioCommand::Play(PathBuf::from(&path)))?;

    let backend = TestBackend::new(80, 24);
    let mut terminal = ratatui::init();
    let mut picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());

    let mut ui = App::new(track_info, tx, picker);
    let app_result = ui.run(&mut terminal);

    ratatui::restore();

    app_result?;

    Ok(())
}
