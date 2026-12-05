/// Where the file breaks and why. The full error quotes the line, which can hold a kept word.
pub(super) fn problem(text: &str, err: &toml::de::Error) -> String {
    let message = without_strings(err.message());
    match err.span() {
        Some(span) => {
            let line = text[..span.start.min(text.len())].matches('\n').count() + 1;
            format!("line {line}, {message}")
        }
        None => message,
    }
}

/// A wrong type quotes the value, as `string "ghbdtn"`, so each quoted string loses its text.
fn without_strings(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let (mut quoted, mut escaped) = (false, false);
    for c in message.chars() {
        if quoted && escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
            out.push(c);
        } else if !quoted {
            out.push(c);
        }
    }
    out
}

/// The release exe on Windows has no console, so a problem goes to the decision log there.
pub(super) fn report(line: std::fmt::Arguments) {
    #[cfg(all(windows, not(test)))]
    crate::log::write(line);
    #[cfg(any(not(windows), test))]
    eprintln!("langflip: {line}");
}
