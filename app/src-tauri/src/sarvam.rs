//! Sarvam Document AI. It costs money, so: a page already answered is never sent again, and the job number
//! is written down as soon as Sarvam gives it, so a crash or lost connection picks the same job up.
use crate::project::write_safely;
use reqwest::blocking::{multipart, Client, RequestBuilder, Response};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const BASE: &str = "https://api.sarvam.ai/doc-ai/v1/job";
/// Rupees for one page, before GST. Shown to the person; Sarvam's bill is what counts.
pub const RUPEES_PER_PAGE: f64 = 0.5;

pub struct Sarvam {
    client: Client,
    key: String,
    base: String,
    pause: Duration,
}

fn net<E: std::fmt::Display>(e: E) -> String {
    format!("could not reach Sarvam: {e}")
}

/// Retry "too busy"; everything else is reported.
fn send(make: impl Fn() -> Result<RequestBuilder, String>, pause: Duration) -> Result<Response, String> {
    let mut tries = 0;
    loop {
        let response = make()?.send().map_err(net)?;
        let status = response.status().as_u16();
        if (status == 429 || status == 503) && tries < 5 {
            std::thread::sleep(pause * (1 << tries));
            tries += 1;
            continue;
        }
        return match status {
            200..=299 => Ok(response),
            401 | 403 => Err("Sarvam did not accept the key. Check it in the settings.".into()),
            402 => Err("Sarvam says the account has no credit left.".into()),
            429 => Err("Sarvam is busy or the account's limit is reached. Try again later.".into()),
            _ => Err(format!("Sarvam answered with error {status}: {}", response.text().unwrap_or_default().chars().take(200).collect::<String>())),
        };
    }
}

impl Sarvam {
    pub fn new(key: String, base: &str, pause: Duration) -> Result<Sarvam, String> {
        let client = Client::builder().timeout(Duration::from_secs(120)).build().map_err(net)?;
        Ok(Sarvam { client, key, base: base.to_string(), pause })
    }

    fn get(&self, url: &str) -> Result<serde_json::Value, String> {
        send(|| Ok(self.client.get(url).header("api-subscription-key", &self.key)), self.pause)?.json().map_err(net)
    }

    /// Read one page, given as a one-page PDF. The text is saved to `out` (a .md file) once and for all.
    pub fn read(&self, pdf: &[u8], out: &Path, cancel: &AtomicBool) -> Result<String, String> {
        if let Ok(text) = std::fs::read_to_string(out) {
            return Ok(text);
        }
        let job_file = out.with_extension("job");
        let job = match std::fs::read_to_string(&job_file) {
            Ok(job) => job,
            Err(_) => {
                let response = send(
                    || {
                        let file = multipart::Part::bytes(pdf.to_vec()).file_name("page.pdf").mime_str("application/pdf").map_err(net)?;
                        let form = multipart::Form::new().part("file", file).text("language", "ta-IN").text("output_format", "md");
                        Ok(self.client.post(format!("{}/parse", self.base)).header("api-subscription-key", &self.key).multipart(form))
                    },
                    self.pause,
                )?;
                let value: serde_json::Value = response.json().map_err(net)?;
                let job = value["job_id"].as_str().ok_or("Sarvam gave no job number")?.to_string();
                write_safely(&job_file, job.as_bytes())?;
                job
            }
        };
        // the job number is used in a web address, so only plain characters are accepted
        if job.is_empty() || !job.chars().all(|c| c.is_ascii_alphanumeric() || "-_:.".contains(c)) || job.contains("..") {
            return Err(format!("unexpected job number in {}", job_file.display()));
        }
        let mut state = String::new();
        for _ in 0..200 {
            if cancel.load(Ordering::Relaxed) {
                return Err("stopped".into());
            }
            state = self.get(&format!("{}/{job}/status", self.base))?["status"].as_str().unwrap_or("").to_string();
            if ["completed", "partially_completed", "failed", "rejected"].contains(&state.as_str()) {
                break;
            }
            std::thread::sleep(self.pause);
        }
        if state == "failed" || state == "rejected" {
            let _ = std::fs::remove_file(&job_file); // a later run may send the page again
            return Err(format!("Sarvam could not read this page (job {state})"));
        }
        if state != "completed" && state != "partially_completed" {
            return Err("Sarvam is taking too long. Run this part again later; you will not be charged twice.".into());
        }
        let url = self.get(&format!("{}/{job}/download-url", self.base))?["url"].as_str().ok_or("Sarvam gave no download address")?.to_string();
        // the address is signed already, so the key is not sent with it
        let zipped = send(|| Ok(self.client.get(&url)), self.pause)?.bytes().map_err(net)?;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zipped)).map_err(net)?;
        let name = zip.file_names().find(|n| n.ends_with(".md")).map(String::from).ok_or("Sarvam's answer holds no text")?;
        let mut text = String::new();
        zip.by_name(&name).map_err(net)?.read_to_string(&mut text).map_err(net)?;
        write_safely(out, text.as_bytes())?;
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// A stand-in for Sarvam on this computer. Returns its address and the log of requests.
    fn fake(fail_status_once: bool) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Vec::new()));
        let (seen, own) = (log.clone(), base.clone());
        std::thread::spawn(move || {
            let mut fail = fail_status_once;
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).unwrap_or(0) == 0 {
                    continue;
                }
                let (mut length, mut keyed) = (0, false);
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let lower = line.to_ascii_lowercase();
                    if let Some(n) = lower.strip_prefix("content-length:") {
                        length = n.trim().parse().unwrap();
                    }
                    keyed |= lower.starts_with("api-subscription-key:");
                    if line == "\r\n" {
                        break;
                    }
                }
                std::io::copy(&mut reader.by_ref().take(length), &mut std::io::sink()).unwrap();
                let Some(path) = first.split(' ').nth(1).map(String::from) else { continue };
                seen.lock().unwrap().push(format!("{path} keyed={keyed}"));
                let (status, body): (u16, Vec<u8>) = if path == "/parse" {
                    (200, br#"{"job_id":"job-1"}"#.to_vec())
                } else if path == "/job-1/status" && std::mem::take(&mut fail) {
                    (500, b"broken".to_vec())
                } else if path == "/job-1/status" {
                    (200, br#"{"status":"completed"}"#.to_vec())
                } else if path == "/job-1/download-url" {
                    (200, format!(r#"{{"url":"{own}/file.zip"}}"#).into_bytes())
                } else {
                    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
                    zip.start_file("page.md", zip::write::SimpleFileOptions::default()).unwrap();
                    zip.write_all("முருகா".as_bytes()).unwrap();
                    (200, zip.finish().unwrap().into_inner())
                };
                write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                stream.write_all(&body).unwrap();
            }
        });
        (base, log)
    }

    #[test]
    fn a_page_is_paid_for_once() {
        let (base, log) = fake(true);
        let dir = std::env::temp_dir().join(format!("nool-sarvam-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("p0001.md");
        let sarvam = Sarvam::new("k".into(), &base, Duration::from_millis(1)).unwrap();
        let go = AtomicBool::new(false);
        // the connection breaks after the page was sent
        assert!(sarvam.read(b"%PDF", &out, &go).is_err());
        assert_eq!(sarvam.read(b"%PDF", &out, &go).unwrap(), "முருகா");
        assert_eq!(sarvam.read(b"%PDF", &out, &go).unwrap(), "முருகா");
        let log = log.lock().unwrap();
        assert_eq!(log.iter().filter(|l| l.starts_with("/parse")).count(), 1, "sent twice: {log:?}");
        assert!(log.iter().any(|l| l == "/file.zip keyed=false"), "the key must not go to the download address");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
