//! Pure message-assembly logic, independent of libpff so it can be unit-tested
//! without the native library or a real .ost file.
//!
//! These helpers are consumed by the `libpff` feature path and by the unit tests;
//! when the feature is off the binary doesn't call them, so silence dead-code noise.
#![cfg_attr(not(feature = "libpff"), allow(dead_code))]

/// Normalize any mix of CRLF/CR/LF line endings to uniform CRLF.
pub fn normalize_crlf(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n")
}

pub fn content_type_header(is_html: bool) -> &'static str {
    if is_html {
        "Content-Type: text/html; charset=utf-8\r\n"
    } else {
        "Content-Type: text/plain; charset=utf-8\r\n"
    }
}

/// Build an RFC-822 `.eml` string from the parts of a message.
///
/// Prefers the original transport headers (present on IMAP-sourced mail);
/// otherwise synthesizes a minimal header block so the body is never lost.
/// Body prefers HTML, falling back to plain text.
pub fn assemble_eml(
    headers: Option<&str>,
    html: Option<&str>,
    text: Option<&str>,
) -> String {
    let mut out = String::new();

    match headers {
        Some(h) if h.contains(':') => {
            out.push_str(&normalize_crlf(h.trim_end()));
            out.push_str("\r\n");
            if !out.to_ascii_lowercase().contains("content-type:") {
                out.push_str(content_type_header(html.is_some()));
            }
            out.push_str("\r\n"); // header/body separator
        }
        _ => {
            out.push_str("MIME-Version: 1.0\r\n");
            out.push_str(content_type_header(html.is_some()));
            out.push_str("\r\n");
        }
    }

    let body = html.or(text).unwrap_or("");
    out.push_str(&normalize_crlf(body));
    if !out.ends_with("\r\n") {
        out.push_str("\r\n");
    }
    out
}

/// Fixed asctime-style stamp for the mbox separator (real date lives in headers).
pub const MBOX_DATE: &str = "Thu Jan  1 00:00:00 1970";

/// Render one mbox entry: a `From ` separator, the message with `>From`
/// quoting, and a trailing blank line.
pub fn mbox_entry(eml: &str) -> String {
    let mut out = String::new();
    out.push_str("From ostconverter@localhost ");
    out.push_str(MBOX_DATE);
    out.push('\n');
    for line in eml.split("\r\n") {
        if line.starts_with("From ") {
            out.push('>');
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push('\n');
    out
}

/// First value of header `name` (case-insensitive) from an assembled .eml,
/// reading only the header block. Used for human-friendly verbose logging.
pub fn header_value<'a>(eml: &'a str, name: &str) -> Option<&'a str> {
    for line in eml.split("\r\n") {
        if line.is_empty() {
            break; // end of header block
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(name) {
                return Some(v.trim());
            }
        }
    }
    None
}

/// Make a string safe to use as a single path component.
pub fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_handles_all_line_endings() {
        assert_eq!(normalize_crlf("a\nb"), "a\r\nb");
        assert_eq!(normalize_crlf("a\r\nb"), "a\r\nb");
        assert_eq!(normalize_crlf("a\rb"), "a\r\nb");
        assert_eq!(normalize_crlf("a\r\nb\nc\rd"), "a\r\nb\r\nc\r\nd");
    }

    #[test]
    fn uses_original_headers_verbatim() {
        let h = "From: a@x.com\r\nSubject: Hi\r\nContent-Type: text/plain";
        let eml = assemble_eml(Some(h), None, Some("body"));
        assert!(eml.starts_with("From: a@x.com\r\nSubject: Hi\r\n"));
        // header/body separator present, body follows
        assert!(eml.contains("\r\n\r\nbody\r\n"));
    }

    #[test]
    fn injects_content_type_when_missing() {
        let h = "From: a@x.com\r\nSubject: Hi";
        let eml = assemble_eml(Some(h), Some("<p>hi</p>"), None);
        assert!(eml.contains("Content-Type: text/html; charset=utf-8\r\n"));
    }

    #[test]
    fn synthesizes_headers_when_absent() {
        let eml = assemble_eml(None, None, Some("just text"));
        assert!(eml.starts_with("MIME-Version: 1.0\r\n"));
        assert!(eml.contains("Content-Type: text/plain; charset=utf-8\r\n"));
        assert!(eml.ends_with("just text\r\n"));
    }

    #[test]
    fn header_only_garbage_is_treated_as_missing() {
        // No colon => not real headers => synthesize.
        let eml = assemble_eml(Some("not-a-header"), None, Some("x"));
        assert!(eml.starts_with("MIME-Version: 1.0\r\n"));
    }

    #[test]
    fn html_preferred_over_text() {
        let eml = assemble_eml(None, Some("<b>h</b>"), Some("plain"));
        assert!(eml.ends_with("<b>h</b>\r\n"));
        assert!(!eml.contains("plain"));
    }

    #[test]
    fn empty_body_still_valid() {
        let eml = assemble_eml(None, None, None);
        assert!(eml.ends_with("\r\n\r\n") || eml.ends_with("\r\n"));
    }

    #[test]
    fn mbox_quotes_from_lines() {
        let eml = "Subject: x\r\n\r\nFrom the start\r\nnormal line\r\n";
        let entry = mbox_entry(eml);
        assert!(entry.starts_with("From ostconverter@localhost "));
        assert!(entry.contains("\n>From the start\n"));
        assert!(entry.contains("\nnormal line\n"));
        assert!(entry.ends_with("\n\n"));
    }

    #[test]
    fn header_value_reads_header_block_only() {
        let eml = "From: a@x.com\r\nSubject: Hello\r\n\r\nSubject: not-a-header\r\n";
        assert_eq!(header_value(eml, "From"), Some("a@x.com"));
        assert_eq!(header_value(eml, "subject"), Some("Hello")); // case-insensitive
        assert_eq!(header_value(eml, "To"), None);
        // body line after the blank separator is ignored
        assert_ne!(header_value(eml, "Subject"), Some("not-a-header"));
    }

    #[test]
    fn sanitize_strips_path_chars() {
        assert_eq!(sanitize("In/Box:2024"), "In_Box_2024");
        assert_eq!(sanitize("  ..weird..  "), "weird");
        assert_eq!(sanitize("a\u{0}b\tc"), "a_b_c");
    }

    #[test]
    fn sanitize_empty_yields_empty() {
        assert_eq!(sanitize("..."), "");
        assert_eq!(sanitize("   "), "");
    }
}
