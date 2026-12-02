use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Locate an FFmpeg tool: prefer `<name>.exe` next to our executable, else PATH.
pub fn tool(name: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(format!("{name}.exe"));
            if p.exists() {
                return p;
            }
        }
    }
    PathBuf::from(name)
}

/// Build a command that never flashes a console window on Windows.
pub fn command(name: &str) -> Command {
    let mut c = Command::new(tool(name));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

pub fn ffmpeg_available() -> bool {
    command("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn fmt_time(t: f64) -> String {
    let t = t.max(0.0);
    let m = (t / 60.0) as u32;
    let s = t - m as f64 * 60.0;
    format!("{:02}:{:05.2}", m, s)
}

/// `h:mm:ss` for the zoomed-out timeline ruler.
pub fn fmt_hms(t: f64) -> String {
    let t = t.max(0.0).round() as u64;
    format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}

// ---------------------------------------------------------------- long command lines

/// Windows refuses to start a program whose command line is longer than 32 767 characters
/// ("The filename or extension is too long", os error 206). Big timelines make FFmpeg's filter
/// graph that long, so past this size the graph is passed in a text file instead.
pub const MAX_COMMAND_CHARS: usize = 20_000;
/// Largest command line we are willing to start (the real limit is 32 767).
pub const HARD_LIMIT_CHARS: usize = 28_000;

fn ffmpeg_major() -> u32 {
    static V: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        let Ok(o) = command("ffmpeg").arg("-version").stdin(Stdio::null()).output() else { return 0 };
        let text = String::from_utf8_lossy(&o.stdout);
        // "ffmpeg version 7.1-full_build..." / "ffmpeg version n7.1.1" / "N-12345-g..." (0 = unknown)
        let rest = text.lines().next().and_then(|l| l.split("version").nth(1)).unwrap_or("").trim();
        let digits: String = rest.trim_start_matches(|c: char| !c.is_ascii_digit()).chars().take_while(|c| c.is_ascii_digit()).collect();
        if rest.starts_with(|c: char| c.is_ascii_digit() || c == 'n') { digits.parse().unwrap_or(0) } else { 0 }
    })
}

fn graph_file() -> PathBuf {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join("ReelForge").join("graphs");
    let _ = std::fs::create_dir_all(&dir);
    // tidy up files from earlier runs
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(false, |a| a.as_secs() > 6 * 3600);
            if old {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    dir.join(format!("graph_{}_{}.txt", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

/// Same as `fit_command_line` with an explicit size limit and FFmpeg major version (testable).
pub fn fit_command_line_with(args: Vec<String>, limit: usize, major: u32) -> Vec<String> {
    let total: usize = args.iter().map(|a| a.len() + 3).sum();
    if total <= limit {
        return args;
    }
    let Some(i) = args.iter().position(|a| a == "-filter_complex") else { return args };
    let Some(graph) = args.get(i + 1).cloned() else { return args };
    let path = graph_file();
    if std::fs::write(&path, graph).is_err() {
        return args;
    }
    let mut out = args;
    // `-/filter_complex <file>` exists from FFmpeg 7; older builds use `-filter_complex_script`
    out[i] = if major >= 7 { "-/filter_complex".to_string() } else { "-filter_complex_script".to_string() };
    out[i + 1] = path.to_string_lossy().into_owned();
    out
}

/// Keep an FFmpeg command line under the operating system's limit (see `MAX_COMMAND_CHARS`).
pub fn fit_command_line(args: Vec<String>) -> Vec<String> {
    let total: usize = args.iter().map(|a| a.len() + 3).sum();
    if total <= MAX_COMMAND_CHARS {
        return args;
    }
    fit_command_line_with(args, MAX_COMMAND_CHARS, ffmpeg_major())
}
