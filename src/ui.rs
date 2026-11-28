use std::error::Error;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use ratatui_image::StatefulImage;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;

use crate::audio::AudioCommand;
use crate::metedata::TrackInfo;

pub struct App {
    track_info: TrackInfo,
    audio_tx: Sender<AudioCommand>,
    image_state: Option<StatefulProtocol>,
    is_paused: bool,
    volume: f32,
    should_quit: bool,
    elapsed: Duration,
    last_tick: Instant,
}

impl App {
    pub fn new(track_info: TrackInfo, audio_tx: Sender<AudioCommand>, picker: Picker) -> Self {
        let image_state = track_info
            .cover_art
            .as_ref()
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .map(|dyn_img| picker.new_resize_protocol(dyn_img));
        Self {
            track_info,
            audio_tx,
            image_state,
            is_paused: false,
            volume: 1.0,
            should_quit: false,
            elapsed: Duration::ZERO,
            last_tick: Instant::now(),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        while !self.should_quit {
            terminal.draw(|frame| self.draw(frame))?;

            if event::poll(Duration::from_millis(100))? {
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
        }
    }

    fn handle_key_event(&mut self, code: KeyCode) -> Result<(), Box<dyn Error>> {
        match code {
            KeyCode::Char(' ') | KeyCode::Char('p') => {
                self.is_paused = !self.is_paused;
                // Reset last_tick on resume so paused time isn't added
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
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                self.audio_tx.send(AudioCommand::Quit)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let vertical_chunks = Layout::vertical([
            Constraint::Min(6),    // Top/Main area
            Constraint::Length(3), // Middle progress bar
            Constraint::Length(3), // Bottom footer
        ])
        .split(frame.area());

        let top_chunks = Layout::horizontal([
            Constraint::Length(20), // Reserved space for album art thumbnail
            Constraint::Min(20),    // Track metadata
        ])
        .split(vertical_chunks[0]);

        let cover_block = Block::default().borders(Borders::ALL).title(" Cover ");
        let inner_area = cover_block.inner(top_chunks[0]);
        frame.render_widget(cover_block, top_chunks[0]);

        if let Some(protocol) = self.image_state.as_mut() {
            let image_widget = StatefulImage::default();
            frame.render_stateful_widget(image_widget, inner_area, protocol);
        } else {
            let fallback =
                Paragraph::new("No Cover Art").style(Style::default().fg(Color::DarkGray));
            frame.render_widget(fallback, inner_area);
        }

        let art_placeholder = Paragraph::new("\n  [ Album Art ]\n  (Milestone 5)")
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL).title(" Cover "));
        frame.render_widget(art_placeholder, top_chunks[0]);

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
        frame.render_widget(gauge, vertical_chunks[1]);

        let status_text = if self.is_paused { "PAUSED" } else { "PLAYING" };
        let status_color = if self.is_paused {
            Color::Yellow
        } else {
            Color::Green
        };

        let footer_line = Line::from(vec![
            Span::styled(
                format!(" {} ", status_text),
                Style::default()
                    .fg(Color::Black)
                    .bg(status_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!("  Vol: {:.0}%  |  ", self.volume * 100.0)),
            Span::styled(
                "[Space/p] Play/Pause   [+/-] Volume   [q] Quit",
                Style::default().fg(Color::Gray),
            ),
        ]);

        let footer = Paragraph::new(footer_line)
            .block(Block::default().borders(Borders::ALL).title(" Controls "));
        frame.render_widget(footer, vertical_chunks[2]);
    }
}

fn format_duration(d: Duration) -> String {
    let total_secs = d.as_secs();
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{:02}:{:02}", mins, secs)
}
