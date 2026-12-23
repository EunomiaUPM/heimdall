/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use std::fs::File;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

const FIRST_PORT: u16 = 22000;

/// A binary of ours with its folder and its config, `config.yaml`. It stops with the test.
pub struct Service {
    pub dir: PathBuf,
    pub port: u16,
    binary: PathBuf,
    variables: Vec<(String, String)>,
    process: Option<Child>,
}

impl Service {
    pub fn new(binary: impl Into<PathBuf>, dir: PathBuf, port: u16) -> Self {
        Self {
            dir,
            port,
            binary: binary.into(),
            variables: Vec::new(),
            process: None,
        }
    }

    pub fn configure(&self, yaml: &str) {
        std::fs::write(self.dir.join("config.yaml"), yaml).unwrap();
    }

    pub fn set_variable(&mut self, name: &str, value: &str) {
        self.variables.push((name.to_string(), value.to_string()));
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn setup(&self) {
        let status = self.command("setup", &[]).status().unwrap();
        assert!(status.success(), "{}", self.log("setup"));
    }

    /// Starts it, and waits until it answers.
    pub async fn start(&mut self, arguments: &[&str]) {
        if let Err(status) = self.try_start(arguments).await {
            panic!("it does not start ({status}): {}", self.log("start"));
        }
    }

    /// Starts it, unless it ends before answering.
    pub async fn try_start(&mut self, arguments: &[&str]) -> Result<(), ExitStatus> {
        let process = self.command("start", arguments).spawn().unwrap();
        self.process = Some(process);
        for _ in 0..600 {
            if let Some(status) = self.process.as_mut().unwrap().try_wait().unwrap() {
                return Err(status);
            }
            if self.is_ready().await {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("it does not answer: {}", self.log("start"));
    }

    pub fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
    }

    /// The log of `command`, `setup` or `start`.
    pub fn log(&self, command: &str) -> String {
        std::fs::read_to_string(self.dir.join(format!("{command}.log"))).unwrap_or_default()
    }

    async fn is_ready(&self) -> bool {
        let answer = reqwest::get(format!("{}/readiness", self.url())).await;
        answer.is_ok_and(|res| res.status().is_success())
    }

    fn command(&self, command: &str, arguments: &[&str]) -> Command {
        let log = File::create(self.dir.join(format!("{command}.log"))).unwrap();
        let mut process = Command::new(&self.binary);
        process
            .args([command, "--env-file"])
            .arg(self.dir.join("config.yaml"))
            .args(arguments)
            .envs(self.variables.iter().cloned())
            .stdout(log.try_clone().unwrap())
            .stderr(log);
        process
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.stop();
    }
}

/// An empty folder for `test`, under `target/tmp`.
pub fn empty_folder(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A port that no other test has. They are below the ones the system gives to outgoing connections.
pub fn free_port() -> u16 {
    static NEXT: AtomicU16 = AtomicU16::new(FIRST_PORT);
    loop {
        let port = NEXT.fetch_add(1, Ordering::Relaxed);
        if TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}
