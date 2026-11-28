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

When a folder is opened, fein lists supported audio files directly inside it
in alphabetical order. It does not scan subfolders.

## Terminal support

fein works in a regular terminal. For full-resolution album art, use a terminal
that supports a graphics protocol such as Kitty, Sixel, or iTerm2. Examples
include Kitty, Ghostty, WezTerm, iTerm2, and Foot. fein detects the available
protocol at startup and falls back to Unicode half-block rendering when a
graphics protocol is unavailable.

## Installation

Prebuilt Linux, macOS, and Windows packages are published on the
[GitHub Releases page](https://github.com/oxyraptor/ramp/releases/latest).

### Install with Cargo

Install the current repository version from Git using the
[Rust toolchain](https://rustup.rs/):

```bash
cargo install --git https://github.com/oxyraptor/ramp.git --locked
```

The installed executable is named `fein`. On Linux, install the ALSA
development libraries before using Cargo; see [Building from source](#building-from-source).

### Ubuntu and Debian

Download the `.deb` package for the latest release from the
[Releases page](https://github.com/oxyraptor/ramp/releases/latest), then install
it with `apt`:

```bash
sudo apt install ./fein_0.1.0-1_amd64.deb
```

`apt` installs the package's declared system dependencies. To uninstall:

```bash
sudo apt remove fein
```

### Linux binary

Download `fein-linux-x86_64.tar.gz` from the
[latest release](https://github.com/oxyraptor/ramp/releases/latest), then
extract and install the binary:

```bash
tar -xzf fein-linux-x86_64.tar.gz
sudo install -m 755 fein /usr/local/bin/fein
```

The standalone binary requires ALSA runtime libraries. If they are not already
installed, install the ALSA runtime package provided by your distribution.

### macOS

Download the archive for your Mac from the
[latest release](https://github.com/oxyraptor/ramp/releases/latest):

- Apple Silicon: `fein-macos-arm64.tar.gz`
- Intel: `fein-macos-x86_64.tar.gz`

For Apple Silicon:

```bash
tar -xzf fein-macos-arm64.tar.gz
sudo install -m 755 fein /usr/local/bin/fein
```

On an Intel Mac, use `fein-macos-x86_64.tar.gz` instead. The release binaries
are not signed or notarized, so macOS may display a security warning.

### Windows

Download `fein-windows-x86_64.zip` from the
[latest release](https://github.com/oxyraptor/ramp/releases/latest), then
extract it:

```powershell
Expand-Archive -Path .\fein-windows-x86_64.zip -DestinationPath "$HOME\fein"
```

Add the extracted `fein` folder to your user `PATH` using **Environment
Variables** in Windows Settings. Open a new PowerShell or Windows Terminal
window afterward to run `fein` from any directory.

## Building from source

### Requirements

- Rust and Cargo. The project uses Rust 2024 edition (Rust 1.85 or newer).
- Git.
- On Linux, ALSA development headers and `pkg-config`.

Install the Linux dependencies using your distribution's package manager:

```bash
# Ubuntu / Debian
sudo apt update
sudo apt install -y libasound2-dev pkg-config

# Fedora
sudo dnf install alsa-lib-devel pkgconf-pkg-config

# Arch Linux
sudo pacman -S alsa-lib pkgconf
```

Clone the repository and build:

```bash
git clone https://github.com/oxyraptor/ramp.git
cd ramp
cargo build --release
```

The executable is created at `target/release/fein` on Linux and macOS, or
`target\release\fein.exe` on Windows. To install it into Cargo's binary
directory instead, run:

```bash
cargo install --path .
```

## Usage

Pass fein a path to one supported audio file or to a folder containing music:

```bash
# Play supported files in a folder (not including its subfolders)
fein ~/Music

# Play one track
fein "~/Music/song with spaces.mp3"
```

On Windows PowerShell, quote paths that contain spaces:

```powershell
fein "D:\Music"
fein "D:\Music\song with spaces.mp3"
```

When running from the cloned repository, use `cargo run --release --` followed
by the path:

```bash
cargo run --release -- ~/Music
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
- **macOS warns about the downloaded app:** Release binaries are not signed or
  notarized. Build from source if you prefer not to run an unsigned binary.

## License

fein is distributed under the [MIT License](LICENSE).
