use std::process::{Child, Command, Stdio};

pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
}

pub fn get_video_info(path: &str) -> VideoInfo {
    let output = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-select_streams", "v:0",
            "-show_entries", "stream=width,height,avg_frame_rate",
            "-show_entries", "format=duration",
            "-of", "csv=p=0",
            path,
        ])
        .output()
        .expect("ffprobe not found");

    let info = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = info.trim().lines().collect();

    let stream_parts: Vec<&str> = lines[0].split(',').collect();
    let width: u32 = stream_parts[0].parse().expect("failed to parse video width");
    let height: u32 = stream_parts[1].parse().expect("failed to parse video height");
    let fps: f64 = {
        let frac: Vec<&str> = stream_parts[2].split('/').collect();
        let num: f64 = frac[0].parse().expect("failed to parse fps numerator");
        let den: f64 = frac[1].parse().expect("failed to parse fps denominator");
        num / den
    };
    let duration: f64 = lines[1].trim().parse().expect("failed to parse duration");

    VideoInfo { width, height, fps, duration }
}

pub fn decode(path: &str, repeat: bool) -> Child {
    let args: Vec<&str>;
    if repeat {
        args = vec![
            "-stream_loop", "-1",
            "-i", path,
            "-f", "rawvideo",
            "-pix_fmt", "rgb24",
            "-"
        ];
    }
    else {
        args = vec![
            "-i", path,
            "-f", "rawvideo",
            "-pix_fmt", "rgb24",
            "-"
        ];
    }

    Command::new("ffmpeg")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("ffmpeg failed to start")
}

pub fn download(url: &str) -> String {
    let tmp = std::env::temp_dir().join("ascii-video-tmp.mp4");
    let tmp_str = tmp.to_str().expect("invalid temp path");

    eprintln!("Downloading video...");
    let status = Command::new("yt-dlp")
        .args(["-o", tmp_str, "--no-playlist", "--merge-output-format", "mp4", url])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("yt-dlp not found — install it with: pip install yt-dlp");

    if !status.success() {
        eprintln!("yt-dlp failed to download video");
        std::process::exit(1);
    }

    tmp_str.to_string()
}