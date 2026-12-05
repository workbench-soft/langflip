//! A local, structured settings page. Configuration and word lists never leave this PC.
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Mutex;

mod document;
mod http;
mod labels;
mod platform;
mod preview;
pub use preview::requested as preview_requested;
mod route;
#[cfg(test)]
mod tests;
mod validation;

struct Context {
    path: PathBuf,
    host: String,
    token: String,
}
static URL: Mutex<Option<String>> = Mutex::new(None);

pub fn open() -> Result<(), String> {
    let mut saved = URL.lock().unwrap_or_else(|error| error.into_inner());
    if saved.is_none() {
        *saved = Some(start(crate::settings::path())?);
    }
    platform::open(saved.as_deref().unwrap())
}

fn start(path: PathBuf) -> Result<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let host = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .to_string();
    let mut random = [0_u8; 32];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let token: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let url = format!("http://{host}/{token}/");
    std::thread::spawn(move || {
        let context = Context { path, host, token };
        for mut stream in listener.incoming().flatten() {
            let response = match http::read(&mut stream, &context) {
                Ok(request) => route::answer(&request, &context),
                Err(status) => {
                    http::Response::error(status, if status == 413 { "invalid" } else { "request" })
                }
            };
            let _ = http::write(&mut stream, response);
        }
    });
    Ok(url)
}
