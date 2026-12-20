//! Exercise the actual binary on an ephemeral loopback port.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const Z: &str =
    "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w";
struct App {
    child: Child,
    host: String,
}
impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl App {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_veilnote"))
            .env("VEILNOTE_PORT", "0")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut first = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut first)
            .unwrap();
        let host = first
            .split_whitespace()
            .nth(1)
            .unwrap()
            .trim_start_matches("http://")
            .to_owned();
        assert!(host.starts_with("127.0.0.1:"));
        Self { child, host }
    }
    fn raw(&self, method: &str, path: &str, headers: &str, body: &str) -> (u16, String, String) {
        let mut stream = TcpStream::connect(&self.host).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(stream,"{method} {path} HTTP/1.1\r\nHost: {}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",self.host,body.len()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, data) = response.split_once("\r\n\r\n").unwrap();
        (
            head.split_whitespace().nth(1).unwrap().parse().unwrap(),
            head.to_ascii_lowercase(),
            data.into(),
        )
    }
    fn post(&self, path: &str, input: Value, status: u16) -> Value {
        let (code, headers, body) = self.raw(
            "POST",
            path,
            "Content-Type: application/json\r\n",
            &input.to_string(),
        );
        assert_eq!(code, status);
        assert!(headers.contains("cache-control: no-store"));
        serde_json::from_str(&body).unwrap()
    }
}

#[test]
fn local_asset_policy_and_no_cache() {
    let a = App::start();
    let (status, head, html) = a.raw("GET", "/", "", "");
    assert_eq!(status, 200);
    for h in [
        "cache-control: no-store",
        "content-security-policy: default-src 'none'",
        "frame-ancestors 'none'",
        "connect-src 'self'",
        "referrer-policy: no-referrer",
        "x-content-type-options: nosniff",
    ] {
        assert!(head.contains(h), "{h}");
    }
    assert!(!html.contains("https://"));
    assert_eq!(a.raw("GET", "/data/train.jsonl", "", "").0, 404);
}

#[test]
fn origin_and_content_type_checks() {
    let a = App::start();
    for header in [
        "Origin: https://example.org\r\n",
        "Origin: null\r\n",
        "Host: other.invalid\r\n",
        "Sec-Fetch-Site: cross-site\r\n",
    ] {
        let (status, head, _) = a.raw(
            "POST",
            "/api/scan",
            &format!("{header}Content-Type: application/json\r\n"),
            "{}",
        );
        assert_eq!(status, 403);
        assert!(!head.contains("access-control-allow-origin"));
    }
    assert_eq!(
        a.raw("POST", "/api/scan", "Content-Type: text/plain\r\n", "{}")
            .0,
        415
    );
    assert_eq!(a.raw("GET", "/api/scan?memo=example", "", "").0, 404);
}

#[test]
fn invalid_inputs_do_not_become_clean_scans() {
    let a = App::start();
    for v in [
        json!({}),
        json!({"memo":null}),
        json!({"memo":[]}),
        json!({"text":"something"}),
        json!({"memo":"x","override":true}),
    ] {
        assert_eq!(a.post("/api/scan", v, 400)["error"], "invalid_input");
    }
    assert_eq!(
        a.raw(
            "POST",
            "/api/scan",
            "Content-Type: application/json\r\n",
            "{"
        )
        .0,
        400
    );
    assert_eq!(
        a.post("/api/scan", json!({"memo":"a".repeat(4097)}), 400)["error"],
        "scan_limit"
    );
    assert_eq!(
        a.post("/api/scan", json!({"memo":"a".repeat(33000)}), 413)["error"],
        "too_large"
    );
}

#[test]
fn scan_to_redaction_to_qr_to_inspection() {
    let a = App::start();
    let memo = "Рақмет! dana@example.org";
    let result = a.post("/api/scan", json!({"memo":memo}), 200);
    assert_eq!(result["bytes"], memo.len());
    assert_eq!(result["findings"][0]["kind"], "EMAIL");
    assert!(result["findings"][0].get("text").is_none());
    assert_eq!(result["redacted"], "Рақмет! […]");
    let meta = a.post("/api/validate", json!({"address":Z}), 200);
    assert_eq!(meta["network"], "testnet");
    let built = a.post(
        "/api/request",
        json!({"network":"testnet","address":Z,"amount":"0.001","memo":result["redacted"]}),
        200,
    );
    let matrix = built["qr"].as_str().unwrap();
    assert!(matrix.len() > 400 && matrix.bytes().all(|b| b == b'0' || b == b'1'));
    let view = a.post("/api/inspect", json!({"uri":built["uri"]}), 200);
    assert_eq!(view["payments"][0]["memo"], result["redacted"]);
    assert_eq!(view["payments"][0]["amount_zec"], "0.001");
}

#[test]
fn request_cannot_bypass_privacy_or_network_checks() {
    let a = App::start();
    for (network, memo, err) in [
        ("mainnet", "coffee", "wrong_network"),
        ("testnet", "dana@example.org", "sensitive_memo"),
    ] {
        let result = a.post(
            "/api/request",
            json!({"network":network,"address":Z,"memo":memo}),
            400,
        );
        assert_eq!(result["error"], err);
        assert!(result.get("uri").is_none() && result.get("qr").is_none());
        assert!(!result.to_string().contains(memo));
    }
    assert_eq!(
        a.post(
            "/api/request",
            json!({"network":"testnet","address":Z,"amount":1.01}),
            400
        )["error"],
        "invalid_input"
    );
}
#[test]
fn hidden_characters_do_not_allow_a_split_id() {
    let a = App::start();
    let result = a.post("/api/scan", json!({"memo":"ID 000000\u{200b}000000"}), 200);
    assert_eq!(result["redacted"], "ID […]");
}
#[test]
fn no_submitted_secrets_in_diagnostics_or_errors() {
    let mut a = App::start();
    let marker = "private-marker@example.com";
    a.post("/api/scan", json!({"memo":marker}), 200);
    let error = a.post(
        "/api/inspect",
        json!({"uri":format!("zcash:invalid?label={marker}")}),
        400,
    );
    assert!(!error.to_string().contains(marker));
    a.child.kill().unwrap();
    a.child.wait().unwrap();
    let mut log = String::new();
    a.child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut log)
        .unwrap();
    a.child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut log)
        .unwrap();
    assert!(!log.contains(marker));
}
