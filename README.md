# Ramp

Ramp is a small music player I'm building while learning Rust. It plays one audio file from the command line, shows its title, artist, and album, and lets you control playback with a few keys.

## What it can do

- Play an audio file
- Show its title, artist, and album when that information is in the file
- Pause or resume playback
- Turn the volume up or down
- Quit playback

## Requirements

- Rust and Cargo
- An audio file to play

## Run on Linux

From the project folder, run:

```bash
cargo run --release -- "Songs/O Rangrez.mp3"
```

You can use a different file by replacing the path with the path to your audio file.

## Run natively on Windows from WSL

I develop in WSL, but playback there had crackling, popping, and static. This kind of glitch can happen when an audio buffer runs out before the next chunk of sound is ready. WSL2 sends audio through a virtualized bridge to Windows, and small timing delays along that path can cause buffer underruns.

Running the Windows `.exe` natively avoids WSL's audio bridge and lets the player use Windows' audio output directly. That gives the audio a more reliable path and avoids the glitches I was hearing.

First, install the MinGW cross-compiler and add Rust's Windows target:

```bash
sudo apt update
sudo apt install -y mingw-w64
rustup target add x86_64-pc-windows-gnu
```

From the project folder, build the Windows version:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

The Windows executable is currently named `termix.exe` because the Cargo package still uses the old name. Run it with a Windows-style path to your audio file:

```bash
./target/x86_64-pc-windows-gnu/release/termix.exe "$(wslpath -w 'Songs/O Rangrez.mp3')"
```

Keep the quotes around the `wslpath` command, especially if your file or folder names contain spaces. To play another file, replace `Songs/O Rangrez.mp3` with its path relative to the project folder.

## Controls

Once the player starts, enter one of these commands and press Enter:

| Key | Action |
| --- | --- |
| `p` | Pause or resume |
| `+` | Turn the volume up |
| `-` | Turn the volume down |
| `q` | Quit |

That's pretty much the whole project for now. I hate windows, but at least this gets the audio playing.

## Author

Oxyraptor
