//! Writes what photo mode plays as a video, frame by frame, so it's smooth however slow the computer is.
//! The pictures go to ffmpeg, which has to be installed. The sound is mixed here and added at the end.

use raylib::ffi;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const RATE: f32 = 60.0;

pub struct Film {
    child: Child,
    size: (i32, i32),
    /// The silent video, the sound, and where the finished one goes.
    files: [PathBuf; 3],
    pub frames: u32,
}

fn ffmpeg(args: &[&str], files: &[(&str, &Path)], out: &Path) -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-y", "-v", "error"]);
    for (flag, f) in files {
        c.arg(flag).arg(f);
    }
    c.args(args).arg(out);
    #[cfg(windows)]
    {
        // Without a black window popping up.
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

impl Film {
    pub fn start(folder: &Path, stamp: u128) -> Result<Film, String> {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        // What is really in the window's picture, which isn't always the size of the window.
        let size = unsafe { (ffi::GetRenderWidth(), ffi::GetRenderHeight()) };
        let files = ["silent.mp4", "wav", "mp4"].map(|e| folder.join(format!("film-{stamp}.{e}")));
        let wide = format!("{}x{}", size.0, size.1);
        let args = ["-f", "rawvideo", "-pix_fmt", "rgba", "-s", &wide, "-r", "60", "-i", "-", "-vf", "crop=trunc(iw/2)*2:trunc(ih/2)*2", "-c:v", "libx264", "-preset", "fast", "-crf", "16", "-pix_fmt", "yuv420p"];
        let child = ffmpeg(&args, &[], &files[0])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Filming needs ffmpeg, and it isn't installed. A screen recorder works too")?;
        Ok(Film { child, size, files, frames: 0 })
    }

    /// Adds what is on the screen.
    pub fn frame(&mut self) -> Result<(), String> {
        let ok = unsafe {
            ffi::rlDrawRenderBatchActive();
            let img = ffi::LoadImageFromScreen();
            let same = (img.width, img.height) == self.size && !img.data.is_null();
            let all = if same { std::slice::from_raw_parts(img.data as *const u8, (img.width * img.height * 4) as usize) } else { &[] };
            let ok = same && self.child.stdin.as_mut().is_some_and(|i| i.write_all(all).is_ok());
            ffi::UnloadImage(img);
            ok
        };
        self.frames += 1;
        if ok { Ok(()) } else { Err("The film stopped: the window changed its size, or ffmpeg gave up".into()) }
    }

    /// Finishes the file and gives its name.
    pub fn end(mut self, sound: &[[f32; 2]], rate: u32) -> Result<String, String> {
        drop(self.child.stdin.take());
        let bad = || "ffmpeg couldn't write the film".to_string();
        if !self.child.wait().is_ok_and(|s| s.success()) {
            return Err(bad());
        }
        let [silent, wav, out] = &self.files;
        write_wav(wav, sound, rate).map_err(|e| e.to_string())?;
        let mut join = ffmpeg(&["-c:v", "copy", "-c:a", "aac", "-b:a", "256k", "-shortest"], &[("-i", silent), ("-i", wav)], out);
        if !join.status().is_ok_and(|s| s.success()) {
            return Err(bad());
        }
        let _ = std::fs::remove_file(silent);
        let _ = std::fs::remove_file(wav);
        Ok(out.file_name().unwrap_or_default().to_string_lossy().into())
    }
}

fn write_wav(file: &Path, sound: &[[f32; 2]], rate: u32) -> std::io::Result<()> {
    let size = sound.len() as u32 * 4;
    let mut b = Vec::with_capacity(size as usize + 44);
    b.extend(b"RIFF");
    b.extend((36 + size).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1, 0, 2, 0]);
    b.extend(rate.to_le_bytes());
    b.extend((rate * 4).to_le_bytes());
    b.extend([4, 0, 16, 0]);
    b.extend(b"data");
    b.extend(size.to_le_bytes());
    for s in sound.iter().flatten() {
        b.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(file, b)
}
