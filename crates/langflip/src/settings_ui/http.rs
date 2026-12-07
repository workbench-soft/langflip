use super::Context;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub(super) struct Request {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
}
pub(super) struct Response {
    pub status: u16,
    pub kind: &'static str,
    pub body: Vec<u8>,
}
impl Response {
    pub fn error(status: u16, code: &str) -> Self {
        Self::json(status, serde_json::json!({"error": code}))
    }
    pub fn json(status: u16, value: serde_json::Value) -> Self {
        Self {
            status,
            kind: "application/json",
            body: value.to_string().into_bytes(),
        }
    }
    pub fn asset(kind: &'static str, text: &'static str) -> Self {
        Self {
            status: 200,
            kind,
            body: text.as_bytes().to_vec(),
        }
    }
}
pub(super) fn read(stream: &mut TcpStream, context: &Context) -> Result<Request, u16> {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|_| 500_u16)?;
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        let mut byte = [0_u8];
        if bytes.len() >= 8192 || stream.read_exact(&mut byte).is_err() {
            return Err(400);
        }
        bytes.push(byte[0]);
    }
    let headers = std::str::from_utf8(&bytes).map_err(|_| 400_u16)?;
    let mut lines = headers.lines();
    let mut first = lines.next().ok_or(400_u16)?.split_whitespace();
    let method = first.next().ok_or(400_u16)?.to_owned();
    let path = first.next().ok_or(400_u16)?.to_owned();
    let mut host = None;
    let mut origin = None;
    let mut size = 0;
    for line in lines.filter(|line| !line.is_empty()) {
        let (key, value) = line.split_once(':').ok_or(400_u16)?;
        match key.to_ascii_lowercase().as_str() {
            "host" => host = Some(value.trim()),
            "origin" => origin = Some(value.trim()),
            "content-length" => size = value.trim().parse::<usize>().map_err(|_| 400_u16)?,
            "transfer-encoding" => return Err(400),
            _ => {}
        }
    }
    if host != Some(&context.host) {
        return Err(403);
    }
    if method != "GET" && origin != Some(format!("http://{}", context.host).as_str()) {
        return Err(403);
    }
    if size > 2 * 1024 * 1024 {
        return Err(413);
    }
    let mut body = vec![0; size];
    stream.read_exact(&mut body).map_err(|_| 400_u16)?;
    Ok(Request { method, path, body })
}
pub(super) fn write(stream: &mut TcpStream, response: Response) -> std::io::Result<()> {
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    write!(
        stream,
        "HTTP/1.1 {} Response\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\nConnection: close\r\n\r\n",
        response.status,
        response.kind,
        response.body.len()
    )?;
    stream.write_all(&response.body)
}
