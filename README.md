# fein

**fein** is a keyboard-driven terminal music player (TUI) written in Rust. Play
an audio file or a folder of tracks, browse an interactive playlist, view
embedded album art and metadata, and follow playback with a live spectrogram.

## Features

- **Cross-platform audio playback** on Linux, macOS, and Windows, powered by
  [`rodio`](https://github.com/RustAudio/rodio).
- **Supported formats:** MP3, FLAC, WAV, OGG, M4A, and AAC.
- **Embedded album art** rendered with supported terminal graphics protocols
  such as Sixel, Kitty, or iTerm2, with a Unicode half-block fallback.
- **Live spectrogram:** a scrolling, 64-band logarithmic frequency display,
  analyzed with Hann windowing and the Goertzel algorithm. The range starts at
  40 Hz and extends to 16 kHz, or to the track's Nyquist frequency when lower.
- **Interactive playlist:** open a single track or list supported files in a
  folder, then select and play tracks without restarting fein.
- **Track information:** view the title, artist, album, and duration when
  available in the track's metadata.
- **Keyboard controls** for playback, playlist navigation, and volume.

## What the interface shows

- **Cover and track information** at the top of the screen.
- **Playlist and spectrogram** side by side in the main panel.
- **Playback progress and controls** along the bottom.

![fein terminal music player interface](assets/fein-interface.png)

When a folder is opened, fein lists supported audio files directly inside it
in alphabetical order. It does not scan subfolders.

## Terminal support

fein works in a regular terminal. For full-resolution album art, use a terminal
that supports a graphics protocol such as Kitty, Sixel, or iTerm2. Examples
include Kitty, Ghostty, WezTerm, iTerm2, and Foot. fein detects the available
protocol at startup and falls back to Unicode half-block rendering when a
graphics protocol is unavailable.

## Availability

Download the latest [fein release](https://github.com/oxyraptor/ramp/releases/latest)
for Linux, macOS, or Windows. Release `v0.1.0` includes:

| Platform | Download |
| :--- | :--- |
| Linux x86_64 | [`.tar.gz`](https://github.com/oxyraptor/ramp/releases/download/v0.1.0/fein-linux-x86_64.tar.gz) or [`.deb`](https://github.com/oxyraptor/ramp/releases/download/v0.1.0/fein_0.1.0-1_amd64.deb) |
| macOS Apple Silicon | [`.tar.gz`](https://github.com/oxyraptor/ramp/releases/download/v0.1.0/fein-macos-arm64.tar.gz) |
| macOS Intel | [`.tar.gz`](https://github.com/oxyraptor/ramp/releases/download/v0.1.0/fein-macos-x86_64.tar.gz) |
| Windows x86_64 | [`.zip`](https://github.com/oxyraptor/ramp/releases/download/v0.1.0/fein-windows-x86_64.zip) |

Extract the archive, then run `fein` from a terminal. Ubuntu/Debian users can
instead install the `.deb` package:

```bash
sudo apt install ./fein_0.1.0-1_amd64.deb
fein
```

You can also build and run fein from source as described below.

## Building from source

### Requirements

- Rust and Cargo. The project uses Rust 2024 edition (Rust 1.85 or newer).
- Git.
- On Linux, ALSA development headers and `pkg-config` must be available.

Clone the repository and build:

```bash
git clone https://github.com/oxyraptor/ramp.git
cd ramp
cargo build --release
```

The executable is created at `target/release/fein` on Linux and macOS, or
`target\release\fein.exe` on Windows.

## Usage

Pass the path to one supported audio file or to a folder as an argument to
`cargo run`:

```bash
# Play supported files in a folder (not including its subfolders)
cargo run --release -- ~/Music

# Play one track
cargo run --release -- "~/Music/song with spaces.mp3"
```

On Windows PowerShell:

```powershell
cargo run --release -- "D:\Music"
cargo run --release -- "D:\Music\song with spaces.mp3"
```

## Keybindings

| Key | Action |
| :--- | :--- |
| `Space` or `p` | Pause or resume playback |
| `Down` or `j` | Move the playlist selection down |
| `Up` or `k` | Move the playlist selection up |
| `Enter` | Play the selected track |
| `n` | Play the next track |
| `b` | Play the previous track |
| `+` or `=` | Increase volume by 10% (up to 150%) |
| `-` | Decrease volume by 10% (down to 0%) |
| `q` or `Esc` | Quit |

## Troubleshooting

- **No sound on Linux:** Check that an audio output device is available and
  that the required ALSA runtime libraries are installed.
- **Album art is missing:** The track may not contain embedded cover art.
  Terminal graphics support affects image quality; without a supported
  graphics protocol, fein uses its half-block fallback.
- **A folder has no tracks:** fein only lists supported audio files directly
  inside the selected folder; it does not search nested folders.
- **A path contains spaces:** Put the complete path in quotes.

## License

fein is distributed under the [MIT License](LICENSE).
