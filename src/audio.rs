use std::process::{Child, Command, Stdio};

pub struct AudioPlayer {
    child: Child,
}

impl AudioPlayer {
    pub fn start(path: &str, repeat: bool) -> Self {
        let mut args = vec!["-nodisp", "-autoexit", "-loglevel", "quiet"];
        if repeat {
            args.extend(["-loop", "0"]);
        }
        args.push(path);

        let child = Command::new("ffplay")
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("ffplay failed to start");

        Self { child }
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}