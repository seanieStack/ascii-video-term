const VALID_VIDEO_EXTENSIONS: [&str; 1] = ["mp4"];
const VALID_IMAGE_EXTENSIONS: [&str; 2] = ["png", "jpg"];

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: cargo run {{image}}");
        std::process::exit(1);
    }
    let path = &args[1];

    let valid_file = check_valid_file(&path);

    if !valid_file {
        eprintln!("{} is not a valid file", path);
        std::process::exit(1);
    }

    let file_type = check_file_type(&path);

    if file_type == "video" {
        handle_video(&path)
    } else if file_type == "image" {
        handle_image(&path)
    } else {
        eprintln!("{} is not a video or image", path);
        std::process::exit(1);
    }
}

fn check_valid_file(path: &str) -> bool {
    match std::fs::exists(&path) {
        Ok(true) => true,
        Ok(false) => false,
        Err(_) => false,
    }
}

fn check_file_type(path: &str) -> &str {
    let parts: Vec<&str> = path.split('.').collect();
    let ext = parts.last().unwrap_or(&"invalid");

    if VALID_VIDEO_EXTENSIONS.contains(ext) {
        "video"
    } else if VALID_IMAGE_EXTENSIONS.contains(ext) {
        "image"
    } else {
        "invalid"
    }
}

fn handle_video(path: &str) {}

fn handle_image(path: &str) {}
