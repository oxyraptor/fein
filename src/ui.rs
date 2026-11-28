use crate::audio::AudioSamples;
use std::collections::VecDeque;
use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use ratatui_image::StatefulImage;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;

use crate::audio::AudioCommand;
use crate::metedata::TrackInfo;

const SPECTRUM_SAMPLE_COUNT: usize = 1024;
const SPECTRUM_BANDS: usize = 64;
const SPECTROGRAM_HISTORY_LIMIT: usize = 512;

pub struct App {
    track_info: TrackInfo,
    audio_tx: Sender<AudioCommand>,
    audio_samples: Arc<AudioSamples>,
    image_state: Option<StatefulProtocol>,
    is_paused: bool,
    volume: f32,
    should_quit: bool,
    elapsed: Duration,
    last_tick: Instant,
    playlist: Vec<PathBuf>,
    current_index: usize,
    list_state: ListState,
    picker: Picker,
    spectrogram_history: VecDeque<Vec<f32>>,
    spectrogram_max_frequency: u32,
}

impl App {
    pub fn new(
        track_info: TrackInfo,
        playlist: Vec<PathBuf>,
        audio_tx: Sender<AudioCommand>,
        audio_samples: Arc<AudioSamples>,
        picker: Picker,
    ) -> Self {
        let image_state = track_info
            .cover_art
            .as_ref()
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .map(|dyn_img| picker.new_resize_protocol(dyn_img));
        Self {
            track_info,
            audio_tx,
            audio_samples,
            image_state,
            is_paused: false,
            volume: 1.0,
            should_quit: false,
            elapsed: Duration::ZERO,
            last_tick: Instant::now(),
            playlist,
            current_index: 0,
            list_state: ListState::default().with_selected(Some(0)),
            picker,
            spectrogram_history: VecDeque::new(),
            spectrogram_max_frequency: 16_000,
        }
    }

    pub fn load_track(&mut self, index: usize) -> Result<(), Box<dyn Error>> {
        let Some(path) = self.playlist.get(index).cloned() else {
            return Ok(());
        };

        let new_info = TrackInfo::from_path(&path)?;

        self.image_state = new_info
            .cover_art
            .as_ref()
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .map(|dyn_img| self.picker.new_resize_protocol(dyn_img));

        self.track_info = new_info;
        self.elapsed = Duration::ZERO;
        self.last_tick = Instant::now();
        self.is_paused = false;
        self.current_index = index;
        self.list_state.select(Some(index));
        self.spectrogram_history.clear();

        self.audio_tx.send(AudioCommand::Play(path))?;

        Ok(())
    }
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        while !self.should_quit {
            terminal.draw(|frame| self.draw(frame))?;

            if event::poll(Duration::from_millis(30))? {
                if let event::Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key_event(key.code)?;
                    }
                }
            }

            self.on_tick();
        }
        Ok(())
    }

    fn on_tick(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.last_tick);
        self.last_tick = now;

        if !self.is_paused {
            self.elapsed = (self.elapsed + delta).min(self.track_info.duration);
            self.update_spectrogram();
        }
    }

    fn update_spectrogram(&mut self) {
        let Some((samples, sample_rate)) = self.audio_samples.recent_samples(SPECTRUM_SAMPLE_COUNT)
        else {
            return;
        };

        self.spectrogram_max_frequency = (sample_rate / 2).min(16_000).max(40);
        self.spectrogram_history
            .push_back(compute_spectrum(&samples, sample_rate));
        if self.spectrogram_history.len() > SPECTROGRAM_HISTORY_LIMIT {
            self.spectrogram_history.pop_front();
        }
    }

    fn handle_key_event(&mut self, code: KeyCode) -> Result<(), Box<dyn Error>> {
        match code {
            KeyCode::Char(' ') | KeyCode::Char('p') => {
                self.is_paused = !self.is_paused;
                self.last_tick = Instant::now();
                self.audio_tx.send(AudioCommand::TogglePause)?;
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.volume = (self.volume + 0.1).clamp(0.0, 1.5);
                self.audio_tx.send(AudioCommand::SetVolume(self.volume))?;
            }
            KeyCode::Char('-') => {
                self.volume = (self.volume - 0.1).clamp(0.0, 1.5);
                self.audio_tx.send(AudioCommand::SetVolume(self.volume))?;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.list_state.select_next();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.list_state.select_previous();
            }
            KeyCode::Enter => {
                if let Some(idx) = self.list_state.selected() {
                    self.load_track(idx)?;
                }
            }
            KeyCode::Char('n') => {
                if !self.playlist.is_empty() {
                    let next = (self.current_index + 1) % self.playlist.len();
                    self.load_track(next)?;
                }
            }
            KeyCode::Char('b') => {
                if !self.playlist.is_empty() {
                    let prev = (self.current_index + self.playlist.len() - 1) % self.playlist.len();
                    self.load_track(prev)?;
                }
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                self.audio_tx.send(AudioCommand::Quit)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        // Vertical layout: Top (Cover + Info), Playlist, Progress Bar, Footer
        let vertical_chunks = Layout::vertical([
            Constraint::Length(10), // Top: Album art & Metadata
            Constraint::Min(5),     // Middle: Playlist pane
            Constraint::Length(3),  // Progress bar
            Constraint::Length(3),  // Controls footer
        ])
        .split(frame.area());

        // Split top area horizontally: Cover art on left, metadata on right
        let top_chunks = Layout::horizontal([Constraint::Length(22), Constraint::Min(20)])
            .split(vertical_chunks[0]);

        // 1. Cover Art Box
        let cover_block = Block::default().borders(Borders::ALL).title(" Cover ");
        let inner_area = cover_block.inner(top_chunks[0]);
        frame.render_widget(cover_block, top_chunks[0]);

        if let Some(protocol) = self.image_state.as_mut() {
            let image_widget = StatefulImage::default();
            frame.render_stateful_widget(image_widget, inner_area, protocol);
        } else {
            let no_art =
                Paragraph::new("\n  No Cover Art").style(Style::default().fg(Color::DarkGray));
            frame.render_widget(no_art, inner_area);
        }

        // 2. Track Metadata Box
        let metadata_lines = vec![
            Line::from(vec![
                Span::styled("Title:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    &self.track_info.title,
                    Style::default()
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Artist: ", Style::default().fg(Color::DarkGray)),
                Span::styled(&self.track_info.artist, Style::default().fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::styled("Album:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(&self.track_info.album, Style::default().fg(Color::Gray)),
            ]),
        ];
        let info_widget = Paragraph::new(metadata_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Now Playing "),
        );
        frame.render_widget(info_widget, top_chunks[1]);

        // 3. Playlist Pane
        let items: Vec<ListItem> = self
            .playlist
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let name = path
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown File");

                let label = if i == self.current_index {
                    format!("♪ {}", name)
                } else {
                    format!("  {}", name)
                };

                let style = if i == self.current_index {
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                ListItem::new(label).style(style)
            })
            .collect();

        let playlist_title = format!(
            " Playlist ({}/{}) ",
            self.current_index + 1,
            self.playlist.len()
        );

        let playlist_widget = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(playlist_title))
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

        let middle_chunks =
            Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)])
                .split(vertical_chunks[1]);
        frame.render_stateful_widget(playlist_widget, middle_chunks[0], &mut self.list_state);
        self.draw_spectrogram(frame, middle_chunks[1]);

        // 4. Progress Bar Gauge
        let total_secs = self.track_info.duration.as_secs_f64();
        let ratio = if total_secs > 0.0 {
            (self.elapsed.as_secs_f64() / total_secs).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let progress_label = format!(
            "{} / {}",
            format_duration(self.elapsed),
            format_duration(self.track_info.duration)
        );

        let gauge = Gauge::default()
            .block(Block::default().borders(Borders::ALL).title(" Progress "))
            .gauge_style(Style::default().fg(Color::Cyan).bg(Color::DarkGray))
            .ratio(ratio)
            .label(progress_label);
        frame.render_widget(gauge, vertical_chunks[2]);

        // 5. Controls Footer
        let status_text = if self.is_paused { "PAUSED" } else { "PLAYING" };
        let controls = Paragraph::new(format!(
            " {}  |  Space/P: Pause  |  +/-: Volume  |  N/B: Track  |  Q/Esc: Quit ",
            status_text
        ))
        .block(Block::default().borders(Borders::ALL));
        frame.render_widget(controls, vertical_chunks[3]);
    }

    fn draw_spectrogram(&self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" SPECTROGRAM / LIVE ");
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let chunks = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(inner);
        let chart_area = chunks[0];
        let width = chart_area.width as usize;
        let height = chart_area.height as usize;
        if width == 0 || height == 0 {
            return;
        }

        let visible_frames: Vec<&Vec<f32>> = self
            .spectrogram_history
            .iter()
            .rev()
            .take(width)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        let lines: Vec<Line> = (0..height)
            .map(|row| {
                let band = if height == 1 {
                    SPECTRUM_BANDS - 1
                } else {
                    (height - row - 1) * (SPECTRUM_BANDS - 1) / (height - 1)
                };
                let spans: Vec<Span<'static>> = (0..width)
                    .map(|column| {
                        let intensity = visible_frames
                            .get(column)
                            .map(|frame| frame[band])
                            .unwrap_or(0.0);
                        Span::styled(" ", Style::default().bg(spectrogram_color(intensity)))
                    })
                    .collect();
                Line::from(spans)
            })
            .collect();
        frame.render_widget(Paragraph::new(lines), chart_area);

        let scale = Line::from(vec![
            Span::styled(" 40 Hz ", Style::default().fg(Color::DarkGray)),
            Span::styled("▁▂▃▄▅▆▇█", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!(
                    " {:.0} kHz ",
                    self.spectrogram_max_frequency as f32 / 1000.0
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ]);
        frame.render_widget(Paragraph::new(scale), chunks[1]);
    }
}

fn compute_spectrum(samples: &[f32], sample_rate: u32) -> Vec<f32> {
    if samples.len() < 2 || sample_rate == 0 {
        return vec![0.0; SPECTRUM_BANDS];
    }

    let sample_count = samples.len();
    let windowed: Vec<f32> = samples
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let window = 0.5
                - 0.5 * (std::f32::consts::TAU * index as f32 / (sample_count - 1) as f32).cos();
            sample * window
        })
        .collect();

    let min_frequency = 40.0f32;
    let max_frequency = (sample_rate as f32 / 2.0).min(16_000.0).max(min_frequency);
    (0..SPECTRUM_BANDS)
        .map(|band| {
            let position = band as f32 / (SPECTRUM_BANDS - 1) as f32;
            let frequency = min_frequency * (max_frequency / min_frequency).powf(position);
            let bin = ((frequency * sample_count as f32 / sample_rate as f32).round() as usize)
                .clamp(1, sample_count / 2);
            let omega = std::f32::consts::TAU * bin as f32 / sample_count as f32;
            let coefficient = 2.0 * omega.cos();
            let (mut previous, mut previous_previous) = (0.0, 0.0);
            for sample in &windowed {
                let current = sample + coefficient * previous - previous_previous;
                previous_previous = previous;
                previous = current;
            }

            let power = (previous * previous + previous_previous * previous_previous
                - coefficient * previous * previous_previous)
                .max(0.0);
            let magnitude = 4.0 * power.sqrt() / sample_count as f32;
            let decibels = 20.0 * magnitude.max(1e-6).log10();
            ((decibels + 55.0) / 55.0).clamp(0.0, 1.0)
        })
        .collect()
}

fn spectrogram_color(intensity: f32) -> Color {
    const STOPS: [(u8, u8, u8); 7] = [
        (8, 12, 24),
        (25, 55, 150),
        (0, 170, 210),
        (40, 210, 115),
        (240, 220, 45),
        (255, 85, 35),
        (255, 245, 220),
    ];

    let position = intensity.clamp(0.0, 1.0) * (STOPS.len() - 1) as f32;
    let low = position.floor() as usize;
    let high = (low + 1).min(STOPS.len() - 1);
    let blend = position - low as f32;
    let blend_channel =
        |low: u8, high: u8| (low as f32 * (1.0 - blend) + high as f32 * blend) as u8;
    let red = blend_channel(STOPS[low].0, STOPS[high].0);
    let green = blend_channel(STOPS[low].1, STOPS[high].1);
    let blue = blend_channel(STOPS[low].2, STOPS[high].2);
    Color::Rgb(red, green, blue)
}

fn format_duration(d: Duration) -> String {
    let total_secs = d.as_secs();
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{:02}:{:02}", mins, secs)
}
