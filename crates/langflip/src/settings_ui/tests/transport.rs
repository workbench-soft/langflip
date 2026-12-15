use super::*;
use std::io::{Read, Write};
use std::net::TcpStream;

fn exchange(method: &str, host: &str, origin: &str, path: &str) -> String {
    exchange_raw(&format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nContent-Length: 0\r\n\r\n"
    ))
}

fn exchange_raw(request: &str) -> String {
    let fixture = Fixture::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let response = match http::read(&mut stream, &fixture.0) {
            Ok(request) => route::answer(&request, &fixture.0),
            Err(status) => http::Response::error(status, "request"),
        };
        http::write(&mut stream, response).unwrap();
    });
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut result = String::new();
    stream.read_to_string(&mut result).unwrap();
    worker.join().unwrap();
    result
}

#[test]
fn actual_http_requires_local_host_origin_and_unguessable_path() {
    let good = exchange("GET", "127.0.0.1:1234", "", "/test-token/api");
    assert!(good.starts_with("HTTP/1.1 200"));
    assert!(good.contains("Cache-Control: no-store"));
    assert!(exchange("GET", "rebound.example", "", "/test-token/api").starts_with("HTTP/1.1 403"));
    assert!(
        exchange(
            "POST",
            "127.0.0.1:1234",
            "https://other.example",
            "/test-token/api"
        )
        .starts_with("HTTP/1.1 403")
    );
    assert!(exchange("GET", "127.0.0.1:1234", "", "/wrong-token/api").starts_with("HTTP/1.1 404"));
}

#[test]
fn actual_http_rejects_duplicate_singleton_headers() {
    for header in [
        "hOsT: 127.0.0.1:1234",
        "oRiGiN: http://127.0.0.1:1234",
        "cOnTeNt-LeNgTh: 0",
    ] {
        let response = exchange_raw(&format!(
            concat!(
                "GET /test-token/api HTTP/1.1\r\n",
                "Host: 127.0.0.1:1234\r\n",
                "Origin: http://127.0.0.1:1234\r\n",
                "Content-Length: 0\r\n",
                "{}\r\n\r\n"
            ),
            header
        ));
        assert!(response.starts_with("HTTP/1.1 400"), "{header}");
    }
}
