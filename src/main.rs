mod audio;
mod render;
mod terminal;
mod video;

use std::io::{Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event;
use image::{DynamicImage, RgbImage};

const VALID_VIDEO_EXTENSIONS: [&str; 1] = ["mp4"];
const VALID_IMAGE_EXTENSIONS: [&str; 2] = ["png", "jpg"];

#[derive(Parser)]
#[command(name = "ascii-video", about = "Play videos and images as ASCII art in the terminal")]
struct Args {
    /// File path or URL to play
    input: String,

    /// Loop playback continuously
    #[arg(short, long = "loop")]
    repeat: bool,
}

enum FileType {
    Video,
    Image,
    Download,
}

fn main() {
    let args = Args::parse();

    terminal::setup();
    
    match check_file_type(&args.input) {
        Some(ft @ (FileType::Video | FileType::Image)) => { load_local_file(ft, &args.input, args.repeat)},
        Some(FileType::Download) => {load_download_video(&args.input, args.repeat)},
        None => {
            terminal::restore();
            eprintln!("{} is not a video or image or url", args.input);
            std::process::exit(1);
        }
    }
    terminal::restore();
}

fn load_download_video(url: &str, args_repeat: bool) {
    let path = video::download(&url);
    handle_video(&path, args_repeat);
    let _ = std::fs::remove_file(&path);
}

fn load_local_file(file_type: FileType, path: &str, args_repeat: bool) {
    if !Path::new(&path).exists() {
        terminal::restore();
        eprintln!("{} is not a valid file", path);
        std::process::exit(1);
    }

    match file_type {
        FileType::Video => { handle_video(&path, args_repeat); },
        FileType::Image => { handle_image(&path); },
        _ => unreachable!(),
    }
    
}

fn handle_video(path: &str, repeat: bool) {
    let info = video::get_video_info(path);
    let frame_duration = Duration::from_secs_f64(1.0 / info.fps);
    let bytes_per_frame = (info.width * info.height * 3) as usize;

    let mut audio = audio::AudioPlayer::start(path, repeat);
    let mut ffmpeg_child = video::decode(path, repeat);

    let mut stdout = ffmpeg_child.stdout.take().unwrap();
    let mut buffer = vec![0u8; bytes_per_frame];

    print!("\x1b[2J\x1b[H");
    let _ = std::io::stdout().flush();

    let playback_start = Instant::now();
    let mut frame_start = Instant::now();

    loop {
        if event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(event::Event::Key(key)) = event::read() {
                if key.code == event::KeyCode::Char('q') || key.code == event::KeyCode::Esc {
                    break;
                }
            }
        }

        if stdout.read_exact(&mut buffer).is_err() {
            break;
        }

        let owned = std::mem::replace(&mut buffer, vec![0u8; bytes_per_frame]);
        let img = DynamicImage::ImageRgb8(
            RgbImage::from_raw(info.width, info.height, owned).unwrap(),
        );
        render::render_frame(&img);

        let elapsed_total = playback_start.elapsed().as_secs_f64();
        let display_elapsed = if repeat {
            elapsed_total % info.duration
        } else {
            elapsed_total
        };
        render::render_hud(display_elapsed, info.duration);

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
        frame_start = Instant::now();
    }

    audio.stop();
    let _ = ffmpeg_child.kill();
    let _ = ffmpeg_child.wait();
}

fn handle_image(path: &str) {
    let img = match image::open(path) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("{} {}", path, e);
            std::process::exit(1);
        }
    };
    render::render_frame(&img);
}

fn check_file_type(input: &str) -> Option<FileType> {

    if input.starts_with("http://") || input.starts_with("https://") {
        return Some(FileType::Download);
    }
    
    let ext = Path::new(input).extension()?.to_str()?;
    if VALID_VIDEO_EXTENSIONS.contains(&ext) {
        Some(FileType::Video)
    } else if VALID_IMAGE_EXTENSIONS.contains(&ext) {
        Some(FileType::Image)
    } else {
        None
    }
}