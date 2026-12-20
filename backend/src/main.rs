//! Loopback-only HTTP adapter. All assets are embedded at build time.
use qrcode::QrCode;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use tiny_http::{Header, Method, Request, Response, Server};
use veilnote_core::{
    build_request, classify, inspect_request,
    scan::{redact, scan},
};

type Resp = Response<Cursor<Vec<u8>>>;
const MAX_BODY: usize = 32 * 1024;

fn send(code: u16, content_type: &str, bytes: &[u8]) -> Resp {
    let mut response = Response::from_data(bytes.to_vec()).with_status_code(code);
    for (name, value) in [
        ("Content-Type",content_type),
        ("Cache-Control","no-store"),
        ("Content-Security-Policy","default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"),
        ("X-Content-Type-Options","nosniff"),
        ("X-Frame-Options","DENY"),
        ("Referrer-Policy","no-referrer"),
        ("Cross-Origin-Resource-Policy","same-origin"),
        ("Permissions-Policy","camera=(), microphone=(), geolocation=()"),
    ] {
        response.add_header(Header::from_bytes(name.as_bytes(),value.as_bytes()).unwrap());
    }
    response
}

fn json_response(code: u16, value: Value) -> Resp {
    send(code, "application/json", value.to_string().as_bytes())
}
fn error(code: u16, reason: &str) -> Resp {
    json_response(code, json!({"ok":false,"error":reason}))
}

macro_rules! assets {
    ($url:expr, $($file:literal => $mime:literal),+ $(,)?) => {
        match $url {
            $(concat!("/", $file) => send(200, $mime, include_bytes!(concat!("../../", $file))),)+
            _ => error(404,"not_found"),
        }
    };
}

fn get(url: &str) -> Resp {
    match url {
        "/" => send(
            200,
            "text/html; charset=utf-8",
            include_bytes!("../../index.html"),
        ),
        "/api/health" => json_response(200, json!({"ok":true})),
        _ => assets!(url,
            "style.css" => "text/css",
            "i18n.js" => "text/javascript",
            "app.js" => "text/javascript",
            "assets/mark.svg" => "image/svg+xml",
            "assets/cormorant-garamond-cyrillic-500-italic.woff2" => "font/woff2",
            "assets/cormorant-garamond-cyrillic-500-normal.woff2" => "font/woff2",
            "assets/cormorant-garamond-cyrillic-ext-500-italic.woff2" => "font/woff2",
            "assets/cormorant-garamond-cyrillic-ext-500-normal.woff2" => "font/woff2",
            "assets/cormorant-garamond-latin-500-italic.woff2" => "font/woff2",
            "assets/cormorant-garamond-latin-500-normal.woff2" => "font/woff2",
            "assets/manrope-cyrillic-ext-wght-normal.woff2" => "font/woff2",
            "assets/manrope-cyrillic-wght-normal.woff2" => "font/woff2",
            "assets/manrope-latin-wght-normal.woff2" => "font/woff2",
        ),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scan {
    memo: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Validate {
    address: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    uri: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Build {
    address: String,
    amount: Option<String>,
    memo: Option<String>,
    network: String,
}

fn decode<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, &'static str> {
    serde_json::from_slice(body).map_err(|_| "invalid_input")
}

fn post(path: &str, body: &[u8]) -> Result<Value, &'static str> {
    Ok(match path {
        "/api/scan" => {
            let Scan { memo } = decode(body)?;
            if memo.len() > 4096 {
                return Err("scan_limit");
            }
            let findings = scan(&memo);
            let mut clean = redact(&memo, &findings);
            // Dropping a zero-width character can reveal a previously split pattern.
            if findings.iter().any(|f| f.kind == "INVISIBLE") {
                clean = redact(&clean, &scan(&clean));
            }
            json!({"ok":true,"findings":findings,"redacted":clean,"bytes":memo.len()})
        }
        "/api/validate" => {
            let Validate { address } = decode(body)?;
            let mut value = json!(classify(address.trim())?);
            value["valid"] = json!(true);
            value["ok"] = json!(true);
            value
        }
        "/api/request" => {
            let Build {
                address,
                amount,
                memo,
                network,
            } = decode(body)?;
            let info = classify(address.trim())?;
            if info.network != network {
                return Err("wrong_network");
            }
            let uri = build_request(address.trim(), amount.as_deref(), memo.as_deref())?;
            let verified = inspect_request(&uri)?;
            let qr = QrCode::new(uri.as_bytes()).map_err(|_| "qr_capacity")?;
            let cells: String = qr
                .into_colors()
                .into_iter()
                .map(|x| if x == qrcode::Color::Dark { '1' } else { '0' })
                .collect();
            json!({"ok":true,"uri":uri,"qr":cells,"payment":verified.first().ok_or("invalid_request")?})
        }
        "/api/inspect" => {
            let Link { uri } = decode(body)?;
            json!({"ok":true,"payments":inspect_request(&uri)?})
        }
        _ => return Err("not_found"),
    })
}

fn serve(req: &mut Request, host: &str) -> Resp {
    let values = |name: &'static str| {
        req.headers()
            .iter()
            .filter(move |h| h.field.equiv(name))
            .map(|h| h.value.as_str())
    };
    if !values("Host").eq([host])
        || values("Origin").any(|origin| origin != format!("http://{host}"))
        || values("Sec-Fetch-Site").any(|site| site != "same-origin" && site != "none")
    {
        return error(403, "forbidden");
    }
    if req.method() == &Method::Get {
        return get(req.url());
    }
    if req.method() != &Method::Post {
        return error(405, "method");
    }
    if !values("Content-Type")
        .map(|s| {
            s.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        })
        .eq(["application/json"])
    {
        return error(415, "json_required");
    }
    if req.body_length().is_some_and(|size| size > MAX_BODY) {
        return error(413, "too_large");
    }
    let mut body = Vec::new();
    if req
        .as_reader()
        .take((MAX_BODY + 1) as u64)
        .read_to_end(&mut body)
        .is_err()
    {
        return error(400, "invalid_input");
    }
    if body.len() > MAX_BODY {
        return error(413, "too_large");
    }
    match post(req.url(), &body) {
        Ok(data) => json_response(200, data),
        Err("not_found") => error(404, "not_found"),
        Err(reason) => error(400, reason),
    }
}

fn main() {
    let port = std::env::var("VEILNOTE_PORT")
        .map(|v| v.parse::<u16>().expect("Invalid port"))
        .unwrap_or(8787);
    let server = Server::http(("127.0.0.1", port)).expect("Cannot bind loopback port");
    let host = server.server_addr().to_string();
    println!("Open http://{host}  (Ctrl+C to stop)");
    for mut req in server.incoming_requests() {
        let resp = serve(&mut req, &host);
        let _ = req.respond(resp);
    }
}
