//! [`ExternalAgent`]: an agent in a child process speaking newline-delimited JSON over
//! its stdin and stdout: one request per line to the process, one answer per line back.

use crate::agent::{Closed, GameOver, ProtocolAgent, ProtocolOptions, Transport};
use crate::request::{JsonAnswer, Request};
use mtg_engine::PlayerId;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The longest answer line accepted by default (bytes). A longer line is rejected like
/// any invalid answer (the decision is asked again) and the rest of it is skipped.
pub const DEFAULT_MAX_LINE: usize = 16 << 20;

/// One line read from the agent: its bytes, or why it was rejected (too long).
type Line = Result<Vec<u8>, String>;

/// Reads the agent's output on its own thread, line by line, so that waiting for an
/// answer can time out and a line can't grow without bound.
fn read_lines(stdout: ChildStdout, max_line: usize, tx: std::sync::mpsc::SyncSender<Line>) {
    let mut r = BufReader::new(stdout);
    loop {
        let mut buf = Vec::new();
        let limit = max_line as u64 + 1;
        match (&mut r).take(limit).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let line = if buf.len() > max_line && buf.last() != Some(&b'\n') {
            // Too long: skip to the end of the line.
            let mut rest = Vec::new();
            loop {
                rest.clear();
                match (&mut r).take(1 << 16).read_until(b'\n', &mut rest) {
                    Ok(0) | Err(_) => break,
                    Ok(_) if rest.last() == Some(&b'\n') => break,
                    Ok(_) => {}
                }
            }
            Err(format!("the answer line is longer than {max_line} bytes"))
        } else {
            Ok(buf)
        };
        if tx.send(line).is_err() {
            return;
        }
    }
}

struct Inner {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Line>,
    /// How long to wait for an answer (`None`: forever).
    timeout: Option<Duration>,
    transcript: Option<File>,
    seat: u8,
}

impl Inner {
    fn log(&mut self, dir: &str, line: &str) {
        if let Some(f) = self.transcript.as_mut() {
            let _ = writeln!(f, "{dir}{} {line}", self.seat);
        }
    }

    fn send(&mut self, line: &str) -> Result<(), Closed> {
        self.log(">", line);
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| Closed("stdin closed".into()))?;
        stdin
            .write_all(line.as_bytes())
            .and_then(|_| stdin.write_all(b"\n"))
            .and_then(|_| stdin.flush())
            .map_err(|e| Closed(format!("can't write to the agent process: {e}")))
    }

    /// The next non-empty line: `Ok(Ok(line))`, `Ok(Err(why))` for a line that isn't an
    /// answer (not UTF-8, too long), or `Err` if the agent closed its output or didn't
    /// answer in time (the process is then stopped).
    fn receive(&mut self) -> Result<Result<String, String>, Closed> {
        let deadline = self.timeout.map(|t| Instant::now() + t);
        loop {
            let got = match deadline {
                None => self
                    .lines
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                Some(d) => self
                    .lines
                    .recv_timeout(d.saturating_duration_since(Instant::now())),
            };
            let bytes = match got {
                Ok(Ok(b)) => b,
                Ok(Err(why)) => {
                    self.log("<", &format!("(rejected: {why})"));
                    return Ok(Err(why));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Closed("the agent process closed its output".into()))
                }
                Err(RecvTimeoutError::Timeout) => {
                    let t = self.timeout.unwrap_or_default();
                    self.shut_down(Duration::ZERO);
                    return Err(Closed(format!(
                        "the agent process didn't answer within {:.1} s",
                        t.as_secs_f64()
                    )));
                }
            };
            let Ok(text) = String::from_utf8(bytes) else {
                self.log("<", "(rejected: not UTF-8)");
                return Ok(Err("the answer line isn't valid UTF-8".into()));
            };
            let l = text.trim();
            if l.is_empty() {
                continue;
            }
            self.log("<", l);
            return Ok(Ok(l.to_string()));
        }
    }

    /// Closes stdin and waits up to `wait` for the process to exit, then kills it.
    fn shut_down(&mut self, wait: Duration) {
        self.stdin = None;
        let start = Instant::now();
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) | Err(_) => return,
                Ok(None) if start.elapsed() >= wait => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    return;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.shut_down(Duration::from_secs(2));
    }
}

/// A child process agent's connection. Cloning shares the connection, so the game's
/// agent and its owner (who sends the game-over message) can both use it.
#[derive(Clone)]
pub struct ChildTransport {
    inner: Arc<Mutex<Inner>>,
}

impl ChildTransport {
    /// Starts `command` (run by `sh -c`) as the agent for `seat`.
    pub fn spawn(command: &str, seat: PlayerId) -> std::io::Result<ChildTransport> {
        let mut cmd = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.arg("/C").arg(command);
            c
        } else {
            let mut c = Command::new("sh");
            c.arg("-c").arg(command);
            c
        };
        Self::spawn_command(&mut cmd, seat)
    }

    /// Starts `cmd` as the agent for `seat` (its stderr goes to ours).
    pub fn spawn_command(cmd: &mut Command, seat: PlayerId) -> std::io::Result<ChildTransport> {
        Self::spawn_command_with(cmd, seat, DEFAULT_MAX_LINE)
    }

    /// Like [`ChildTransport::spawn_command`], accepting answer lines of at most
    /// `max_line` bytes (longer ones are rejected as invalid answers).
    pub fn spawn_command_with(
        cmd: &mut Command,
        seat: PlayerId,
        max_line: usize,
    ) -> std::io::Result<ChildTransport> {
        let mut child = cmd
            .env("MTG_AGENT_SEAT", seat.0.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdin = child.stdin.take();
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::other("the agent process has no stdout"));
        };
        let (tx, lines) = sync_channel(4);
        if let Err(e) = std::thread::Builder::new()
            .name(format!("mtg-agent-{}-stdout", seat.0))
            .spawn(move || read_lines(stdout, max_line.max(1), tx))
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        Ok(ChildTransport {
            inner: Arc::new(Mutex::new(Inner {
                child,
                stdin,
                lines,
                timeout: None,
                transcript: None,
                seat: seat.0,
            })),
        })
    }

    /// How long to wait for each answer (`None`, the default: forever). An agent that
    /// doesn't answer in time is stopped, and the engine answers that seat's decisions
    /// with its defaults from then on, as for an agent that exited.
    ///
    /// Stopping kills the process this transport started. [`ChildTransport::spawn`] starts
    /// `sh -c COMMAND`, and the shell may run the agent as a child of its own: write
    /// `exec COMMAND` to make the agent that process. Otherwise the shell is killed, the
    /// agent's input is closed (an agent that reads it then exits), and an agent that
    /// never reads it again keeps running until it exits by itself.
    pub fn set_timeout(&self, timeout: Option<Duration>) {
        self.lock().timeout = timeout;
    }

    /// Appends every line sent (`>seat line`) and received (`<seat line`) to `file`.
    pub fn transcript(&self, file: File) {
        self.lock().transcript = Some(file);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Closes the agent's input and waits briefly for it to exit.
    pub fn shut_down(&self) {
        self.lock().shut_down(Duration::from_secs(2));
    }
}

impl Transport for ChildTransport {
    fn ask(&mut self, req: &Request) -> Result<Result<JsonAnswer, String>, Closed> {
        let line = serde_json::to_string(req).map_err(|e| Closed(e.to_string()))?;
        let mut inner = self.lock();
        inner.send(&line)?;
        Ok(inner.receive()?.and_then(|reply| JsonAnswer::parse(&reply)))
    }

    fn game_over(&mut self, msg: &GameOver) {
        if let Ok(line) = serde_json::to_string(msg) {
            let mut inner = self.lock();
            let _ = inner.send(&line);
        }
    }
}

/// An agent in a child process.
pub type ExternalAgent = ProtocolAgent<ChildTransport>;

/// Starts `command` as the agent for `seat`. Returns the agent (to give to the game) and
/// a handle on its connection (to send the game-over message and shut it down).
pub fn spawn_external(
    command: &str,
    seat: PlayerId,
    options: ProtocolOptions,
) -> std::io::Result<(ExternalAgent, ChildTransport)> {
    let t = ChildTransport::spawn(command, seat)?;
    let agent = ProtocolAgent::new(seat, t.clone(), options).with_name(format!("cmd:{command}"));
    Ok((agent, t))
}
