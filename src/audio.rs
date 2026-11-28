use rodio::source::SeekError;
use rodio::{Decoder, DeviceSinkBuilder, Player, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;
use std::{path::PathBuf, thread};

const SAMPLE_BUFFER_SIZE: usize = 8192;

pub struct AudioSamples {
    samples: Vec<AtomicU32>,
    write_index: AtomicUsize,
    sample_rate: AtomicUsize,
}

impl AudioSamples {
    fn new() -> Self {
        Self {
            samples: (0..SAMPLE_BUFFER_SIZE)
                .map(|_| AtomicU32::new(0.0f32.to_bits()))
                .collect(),
            write_index: AtomicUsize::new(0),
            sample_rate: AtomicUsize::new(0),
        }
    }

    fn reset(&self) {
        for sample in &self.samples {
            sample.store(0.0f32.to_bits(), Ordering::Relaxed);
        }
        self.sample_rate.store(0, Ordering::Relaxed);
        self.write_index.store(0, Ordering::Release);
    }

    fn push(&self, sample: f32) {
        let index = self.write_index.load(Ordering::Relaxed);
        self.samples[index % self.samples.len()].store(sample.to_bits(), Ordering::Relaxed);
        self.write_index
            .store(index.wrapping_add(1), Ordering::Release);
    }

    fn set_sample_rate(&self, sample_rate: u32) {
        self.sample_rate
            .store(sample_rate as usize, Ordering::Release);
    }

    pub fn recent_samples(&self, count: usize) -> Option<(Vec<f32>, u32)> {
        let end = self.write_index.load(Ordering::Acquire);
        let available = end.min(count).min(self.samples.len());
        let sample_rate = self.sample_rate.load(Ordering::Acquire) as u32;
        if available == 0 || sample_rate == 0 {
            return None;
        }

        let start = end - available;
        let padding = count - available;
        let mut result = vec![0.0; count];
        for (offset, sample) in result[padding..].iter_mut().enumerate() {
            let index = start.wrapping_add(offset) % self.samples.len();
            *sample = f32::from_bits(self.samples[index].load(Ordering::Relaxed));
        }

        Some((result, sample_rate))
    }
}

struct AudioTap<S> {
    source: S,
    samples: Arc<AudioSamples>,
    channels: usize,
    channel_index: usize,
    frame_sum: f32,
}

impl<S: Source> AudioTap<S> {
    fn new(source: S, samples: Arc<AudioSamples>) -> Self {
        let channels = usize::from(source.channels().get()).max(1);
        samples.set_sample_rate(source.sample_rate().get());
        Self {
            source,
            samples,
            channels,
            channel_index: 0,
            frame_sum: 0.0,
        }
    }
}

impl<S: Source> Iterator for AudioTap<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.source.next()?;
        self.frame_sum += sample;
        self.channel_index += 1;
        if self.channel_index == self.channels {
            self.samples.push(self.frame_sum / self.channels as f32);
            self.channel_index = 0;
            self.frame_sum = 0.0;
        }
        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.source.size_hint()
    }
}

impl<S: Source> Source for AudioTap<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)
    }
}

pub enum AudioCommand {
    Play(PathBuf),
    TogglePause,
    SetVolume(f32),
    Stop,
    Quit,
}

pub fn spawn_audio_thread() -> (Sender<AudioCommand>, Arc<AudioSamples>) {
    let (tx, rx) = channel();
    let samples = Arc::new(AudioSamples::new());
    let thread_samples = Arc::clone(&samples);
    thread::spawn(move || {
        let stream_handel = DeviceSinkBuilder::open_default_sink()
            .expect("Failed to open default audio output sink");
        let player = Player::connect_new((stream_handel.mixer()));

        while let Ok(cmd) = rx.recv() {
            match cmd {
                AudioCommand::Play(Path) => {
                    player.clear();
                    thread_samples.reset();

                    if let Ok(file) = File::open(&Path) {
                        if let Ok(source) = Decoder::try_from(BufReader::new(file)) {
                            player.append(AudioTap::new(source, Arc::clone(&thread_samples)));
                            player.play();
                        } else {
                            eprintln!("Failed to decode audio file: {:?}", Path);
                        }
                    } else {
                        eprintln!("Failed to open audio file: {:?}", Path);
                    }
                }

                AudioCommand::TogglePause => {
                    if player.is_paused() {
                        player.play();
                    } else {
                        player.pause();
                    }
                }

                AudioCommand::SetVolume(vol) => {
                    let clamped = vol.clamp(0.0, 1.5);
                    player.set_volume(clamped);
                }
                AudioCommand::Stop => {
                    player.stop();
                }
                AudioCommand::Quit => {
                    player.stop();
                    break;
                }
            }
        }
    });
    (tx, samples)
}
