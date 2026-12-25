//! The model runner (llama.cpp's server, shipped beside the app). It is started only while a
//! posting is sorted, listens on 127.0.0.1 on a free port with a one-time key, and is stopped
//! as soon as the answer is in, however reading ends, or with the app if that is closed first.

use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::{Failure, Question};
use job::Job;

/// No console window flashes up for the server.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Loading the 2.5 GB model from disk.
const MOST_STARTING: Duration = Duration::from_secs(120);
/// The slowest measured posting took about three minutes.
const MOST_ANSWERING: Duration = Duration::from_secs(600);

pub struct Runner {
    pub program: PathBuf,
    pub model: PathBuf,
}

/// Stops the runner however asking ends. The job ends it too when the app is closed or crashes
/// meanwhile, and nothing here gets to run.
struct Running(Child, #[allow(dead_code)] Option<Job>);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> Result<u16, Failure> {
    Ok(TcpListener::bind("127.0.0.1:0").and_then(|socket| socket.local_addr()).map_err(|_| Failure::Broken)?.port())
}

fn one_time_key() -> Result<String, Failure> {
    let mut bytes = [0u8; 24];
    getrandom::getrandom(&mut bytes).map_err(|_| Failure::Broken)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

impl Runner {
    pub fn ask(&self, question: &Question) -> Result<String, Failure> {
        let port = free_port()?;
        let key = one_time_key()?;
        let mut command = Command::new(&self.program);
        command
            .arg("-m").arg(&self.model)
            .args(["--host", "127.0.0.1", "--port", &port.to_string(), "--api-key", &key, "-c", "16384", "--no-webui"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command.creation_flags(CREATE_NO_WINDOW);
        let child = command.spawn().map_err(|_| Failure::Broken)?;
        let job = Job::holding(&child).ok();
        let mut running = Running(child, job);
        let base = format!("http://127.0.0.1:{port}");
        let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(MOST_ANSWERING)).build().into();

        let started = Instant::now();
        loop {
            let ready = agent.get(format!("{base}/health")).call().is_ok_and(|response| response.status() == 200);
            if ready {
                break;
            }
            // A server that already ended will never answer.
            if !matches!(running.0.try_wait(), Ok(None)) {
                return Err(Failure::Broken);
            }
            if started.elapsed() > MOST_STARTING {
                return Err(Failure::TooSlow);
            }
            sleep(Duration::from_millis(500));
        }

        let body = json!({
            "messages": [{ "role": "system", "content": question.system }, { "role": "user", "content": question.lines }],
            "temperature": 0,
            "max_tokens": 1500,
            "response_format": { "type": "json_schema", "json_schema": { "name": "sorted", "schema": question.schema } },
            "chat_template_kwargs": { "enable_thinking": false },
        });
        let mut response = agent
            .post(format!("{base}/v1/chat/completions"))
            .header("Authorization", &format!("Bearer {key}"))
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|error| if matches!(error, ureq::Error::Timeout(_)) { Failure::TooSlow } else { Failure::Broken })?;
        if response.status() != 200 {
            return Err(Failure::Broken);
        }
        let reply = response.body_mut().read_to_string().map_err(|_| Failure::Broken)?;
        let reply: Value = serde_json::from_str(&reply).map_err(|_| Failure::Broken)?;
        reply["choices"][0]["message"]["content"].as_str().map(String::from).ok_or(Failure::Broken)
    }
}

/// A Windows job that takes its processes with it: when its last handle closes, they end.
/// Windows closes the app's handles itself when the app ends.
mod job {
    use super::AsRawHandle;
    use std::ffi::c_void;
    use std::process::Child;

    type Handle = *mut c_void;

    const EXTENDED_LIMITS: i32 = 9;
    const KILL_ON_JOB_CLOSE: u32 = 0x2000;

    /// `JOBOBJECT_BASIC_LIMIT_INFORMATION`.
    #[repr(C)]
    #[derive(Default)]
    struct BasicLimits {
        process_time: i64,
        job_time: i64,
        flags: u32,
        least_working_set: usize,
        most_working_set: usize,
        most_processes: u32,
        affinity: usize,
        priority: u32,
        scheduling: u32,
    }

    /// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`.
    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimits {
        basic: BasicLimits,
        io: [u64; 6],
        process_memory: usize,
        job_memory: usize,
        peak_process_memory: usize,
        peak_job_memory: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(security: *const c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(job: Handle, class: i32, information: *const c_void, length: u32) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    pub struct Job(Handle);

    impl Job {
        pub fn holding(child: &Child) -> std::io::Result<Job> {
            let done = |worked: i32| if worked == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) };
            // SAFETY: the calls get a handle made here or owned by `child`, and a struct of the
            // size stated. `Job` closes its handle once.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                done(i32::from(!job.is_null()))?;
                let job = Job(job);
                let limits = ExtendedLimits { basic: BasicLimits { flags: KILL_ON_JOB_CLOSE, ..Default::default() }, ..Default::default() };
                let length = std::mem::size_of::<ExtendedLimits>() as u32;
                done(SetInformationJobObject(job.0, EXTENDED_LIMITS, (&raw const limits).cast(), length))?;
                done(AssignProcessToJobObject(job.0, child.as_raw_handle()))?;
                Ok(job)
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle is this job's own and still open.
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// Whether both the runner and a checked model are on this PC.
pub fn ready(program: &Path, model: &Path) -> bool {
    program.is_file() && model.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows closes the job's handle when the app ends, however it ends.
    #[test]
    fn closing_the_job_ends_the_runner() {
        let mut child = Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap();
        let job = Job::holding(&child).unwrap();
        assert!(matches!(child.try_wait(), Ok(None)));

        drop(job);

        let closed = Instant::now();
        while matches!(child.try_wait(), Ok(None)) && closed.elapsed() < Duration::from_secs(5) {
            sleep(Duration::from_millis(50));
        }
        let ended = !matches!(child.try_wait(), Ok(None));
        let _ = child.kill();
        assert!(ended);
    }
}
