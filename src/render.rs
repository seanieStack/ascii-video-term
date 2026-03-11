use std::fmt::Write as _;
use std::io::{BufWriter, Write};

use image::imageops::FilterType;

use crate::terminal;

const CHARS: &str = "$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{}[]?-_+~<>i!lI;:,\"^`'. ";
const HUD_ROWS: f32 = 2.0;

const RESET: &str = "\x1b[0m";
const CURSOR_TO: &str = "\x1b[";
const FG_RGB: &str = "\x1b[38;2;";
const FG_BLUE: &str = "\x1b[34m";
const FG_DIM: &str = "\x1b[90m";
const FG_WHITE_BG_BLUE: &str = "\x1b[97;44m";
const FG_WHITE_BG_BLACK: &str = "\x1b[37;40m";

pub fn render_frame(img: &image::DynamicImage) {
    let chars: Vec<char> = CHARS.chars().collect();

    let (img_w, img_h) = (img.width() as f32, img.height() as f32);
    let (term_w, term_h) = terminal::size();
    let (term_w, term_h) = (term_w as f32, (term_h as f32) - HUD_ROWS);

    const CHAR_RATIO: f32 = 2.0;

    let scale = (term_w / img_w).min(term_h / (img_h / CHAR_RATIO));

    let new_width = (img_w * scale).max(1.0) as u32;
    let new_height = (img_h * scale / CHAR_RATIO).max(1.0) as u32;

    let new_rgb_img = img
        .resize_exact(new_width, new_height, FilterType::Nearest)
        .to_rgb8();

    let pad_x = ((term_w as u32).saturating_sub(new_width)) / 2;
    let pad_y = ((term_h as u32).saturating_sub(new_height)) / 2;

    let mut frame = String::with_capacity((new_width * new_height) as usize * 20);

    for y in 0..new_height {
        write!(frame, "{}{};{}H", CURSOR_TO, pad_y + y + 1, pad_x + 1).unwrap();
        for x in 0..new_width {
            let [r, g, b] = new_rgb_img.get_pixel(x, y).0;
            let luminance = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
            let idx = luminance as usize * (chars.len() - 1) / 255;
            write!(frame, "{}{};{};{}m{}", FG_RGB, r, g, b, chars[idx]).unwrap();
        }
    }
    frame.push_str(RESET);

    let stdout = std::io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let _ = writer.write_all(frame.as_bytes());
    let _ = writer.flush();
}

pub fn render_hud(elapsed: f64, duration: f64) {
    let (term_w, term_h) = terminal::size();
    let bar_row = term_h - 1;
    let status_row = term_h;
    let bar_width = term_w as usize;

    if bar_width == 0 {
        return;
    }

    let mut out = String::with_capacity(bar_width * 2 + 200);

    let progress = (elapsed / duration).clamp(0.0, 1.0);
    let filled = (progress * bar_width as f64) as usize;

    let elapsed_min = elapsed as u64 / 60;
    let elapsed_sec = elapsed as u64 % 60;
    let total_min = duration as u64 / 60;
    let total_sec = duration as u64 % 60;
    let time_str = format!(" {:02}:{:02} / {:02}:{:02} ", elapsed_min, elapsed_sec, total_min, total_sec);
    let time_start = (bar_width.saturating_sub(time_str.len())) / 2;

    write!(out, "{}{};1H{}", CURSOR_TO, bar_row, RESET).unwrap();
    for i in 0..bar_width {
        if i >= time_start && i < time_start + time_str.len() {
            let ch = time_str.as_bytes()[i - time_start] as char;
            if i < filled {
                write!(out, "{}{}{}", FG_WHITE_BG_BLUE, ch, RESET).unwrap();
            } else {
                write!(out, "{}{}{}", FG_WHITE_BG_BLACK, ch, RESET).unwrap();
            }
        } else if i < filled {
            write!(out, "{}━{}", FG_BLUE, RESET).unwrap();
        } else {
            write!(out, "{}─{}", FG_DIM, RESET).unwrap();
        }
    }

    let left = "";
    let right = "q quit";
    let pad = bar_width.saturating_sub(left.len() + right.len()) + right.len();
    write!(out, "{}{};1H{}{}{:>pad$}{}", CURSOR_TO, status_row, FG_DIM, left, right, RESET).unwrap();

    let stdout = std::io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let _ = writer.write_all(out.as_bytes());
    let _ = writer.flush();
}