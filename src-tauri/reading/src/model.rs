//! The model file: downloaded once on request, resumed after a break, and checked against
//! its published checksum before it is used. Where it comes from is handed in as a `Mirror`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

/// One model file and what it must be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelFile {
    pub name: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The model the app uses, chosen by measuring it on the owner's postings (ticket 03).
pub const QWEN3_4B: ModelFile = ModelFile {
    name: "Qwen3-4B-Q4_K_M.gguf",
    url: "https://huggingface.co/Qwen/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q4_K_M.gguf",
    size: 2_497_280_256,
    sha256: "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5",
};

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Missing,
    /// Part of the file is there, so the download carries on from this many bytes.
    Partial(u64),
    Ready(PathBuf),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Got {
    Ready(PathBuf),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// The line dropped, the mirror refused, or the download was stopped. What came is kept.
    Stopped { at: u64 },
    /// The whole file came but is not the published one; it was thrown away.
    Damaged,
    /// The file could not be written, for example because the disk is full.
    Disk(String),
}

/// A download, from `from` bytes in. A mirror that cannot start part way says so in `from`.
pub struct Served {
    pub from: u64,
    pub body: Box<dyn Read>,
}

pub trait Mirror {
    fn open(&self, url: &str, from: u64) -> Result<Served, Failure>;
}

fn part(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(format!("{}.part", file.name))
}

/// What is on disk. Only a checked download is ever named as the model itself.
pub fn state(dir: &Path, file: &ModelFile) -> State {
    let done = dir.join(file.name);
    if done.is_file() {
        return State::Ready(done);
    }
    match fs::metadata(part(dir, file)) {
        Ok(meta) if meta.len() > 0 => State::Partial(meta.len()),
        _ => State::Missing,
    }
}

/// Downloads the model into `dir`, carrying on from a part already there. `progress` hears
/// bytes done of the total and returns false to stop; what came so far is kept.
pub fn download(dir: &Path, file: &ModelFile, mirror: &dyn Mirror, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<Got, Failure> {
    if let State::Ready(path) = state(dir, file) {
        return Ok(Got::Ready(path));
    }
    let disk = |error: io::Error| Failure::Disk(error.to_string());
    fs::create_dir_all(dir).map_err(disk)?;
    let part = part(dir, file);
    let mut have = fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0);
    if have > file.size {
        have = 0;
    }
    // A part that is already whole only needs its check, which happens below.
    if have < file.size {
        have = fetch_rest(&part, file, mirror, have, progress)?;
    }
    if have < file.size {
        return Err(Failure::Stopped { at: have });
    }
    if checksum(&part).map_err(disk)? != file.sha256 {
        let _ = fs::remove_file(&part);
        return Err(Failure::Damaged);
    }
    let done = dir.join(file.name);
    fs::rename(&part, &done).map_err(disk)?;
    Ok(Got::Ready(done))
}

/// Adds the rest of the file to `part`, returning how many bytes it now has.
fn fetch_rest(part: &Path, file: &ModelFile, mirror: &dyn Mirror, mut have: u64, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<u64, Failure> {
    let disk = |error: io::Error| Failure::Disk(error.to_string());
    let served = mirror.open(file.url, have)?;
    let out = OpenOptions::new().create(true).write(true).truncate(false).open(part).map_err(disk)?;
    // A mirror that starts over overwrites the part instead of adding to it.
    have = served.from.min(have);
    out.set_len(have).map_err(disk)?;
    let mut out = io::BufWriter::new(out);
    io::Seek::seek(&mut out, io::SeekFrom::Start(have)).map_err(disk)?;

    let mut body = served.body;
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let n = match body.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => {
                out.flush().map_err(disk)?;
                return Err(Failure::Stopped { at: have });
            }
        };
        let n = n.min((file.size - have) as usize);
        out.write_all(&chunk[..n]).map_err(disk)?;
        have += n as u64;
        if !progress(have, file.size) {
            out.flush().map_err(disk)?;
            return Err(Failure::Stopped { at: have });
        }
        if have == file.size {
            break;
        }
    }
    out.flush().map_err(disk)?;
    drop(out);
    Ok(have)
}

fn checksum(path: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut file = File::open(path)?;
    let mut chunk = vec![0; 1024 * 1024];
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hash.update(&chunk[..n]);
    }
    Ok(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The real mirror: the model's own site, asked for the rest of the file.
pub struct Web {
    agent: ureq::Agent,
}

impl Default for Web {
    fn default() -> Self {
        Web::with_idle_limit(Duration::from_secs(60))
    }
}

impl Web {
    /// A mirror that gives up when the connection takes 20 s to open or the data stops for
    /// `idle`. The file as a whole takes as long as it takes.
    pub fn with_idle_limit(idle: Duration) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_per_read(Some(idle))
            .max_redirects(8)
            .http_status_as_error(false)
            .build()
            .into();
        Web { agent }
    }
}

impl Mirror for Web {
    fn open(&self, url: &str, from: u64) -> Result<Served, Failure> {
        let stopped = Failure::Stopped { at: from };
        let mut request = self.agent.get(url);
        if from > 0 {
            request = request.header("Range", format!("bytes={from}-"));
        }
        let response = request.call().map_err(|_| stopped.clone())?;
        let served_from = match response.status().as_u16() {
            206 => from,
            200 => 0,
            _ => return Err(stopped),
        };
        let body = response.into_body().into_with_config().limit(u64::MAX).reader();
        Ok(Served { from: served_from, body: Box::new(body) })
    }
}
