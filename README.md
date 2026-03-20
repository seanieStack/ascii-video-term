# ascii-video

Play videos and images as ASCII art in the terminal, with color and audio support.

## Demo

https://github.com/user-attachments/assets/f5cac91e-edc1-48fa-8b58-a57b933362a9


## Features

- Play local video files (`.mp4`) as colored ASCII art
- Display images (`.png`, `.jpg`) as ASCII art
- Download and play videos from URLs via `yt-dlp`
- Audio playback synced with video
- Progress bar HUD with elapsed/total time
- Loop playback with `--loop`
- Automatically scales to fit terminal size

## Dependencies

Requires the following tools on your `PATH`:

- [FFmpeg](https://ffmpeg.org/) (`ffmpeg`, `ffprobe`, `ffplay`)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) (optional, for URL downloads)

## Build

```sh
cargo build --release
```

## Usage

```sh
# Play a local video
ascii-video video.mp4

# Display an image
ascii-video photo.png

# Play from a URL
ascii-video https://www.youtube.com/watch?v=dQw4w9WgXcQ

# Loop a video
ascii-video --loop video.mp4
```

Press `q` or `Esc` to quit.
