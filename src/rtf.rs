//! Minimal RTF handling for message bodies.
//!
//! Outlook/Exchange frequently store a message body only as compressed RTF.
//! libpff decompresses it for us; this module turns that RTF into something a
//! mail client can render:
//!
//! * If the RTF is *encapsulated HTML* (`\fromhtml1`, per MS-OXRTFEX), the
//!   original HTML is reconstructed.
//! * Otherwise the RTF is stripped to readable plain text.
//!
//! This is intentionally small — it is a best-effort fallback, not a full RTF
//! reader — but it covers the common encapsulation Outlook produces.
#![cfg_attr(not(feature = "libpff"), allow(dead_code))]

/// Result of interpreting an RTF body.
pub struct Body {
    /// The reconstructed content.
    pub content: String,
    /// True when `content` is HTML, false when it is plain text.
    pub is_html: bool,
}

/// Interpret an RTF body, returning HTML when it is encapsulated HTML or plain
/// text otherwise. Returns `None` if nothing renderable could be extracted.
pub fn to_body(rtf: &str) -> Option<Body> {
    let is_html = rtf.contains("\\fromhtml1") || rtf.contains("\\fromhtml ");
    let content = extract(rtf, is_html);
    let trimmed = content.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(Body {
            content,
            is_html,
        })
    }
}

#[derive(Clone)]
struct GroupState {
    /// `\htmlrtf` suppression active in this group (RTF-only content to hide).
    htmlrtf: bool,
    /// Group is an ignorable destination whose contents we drop.
    ignore: bool,
    /// Group is an `\*\htmltagN` destination: emit its text as literal HTML.
    htmltag: bool,
}

/// Map a control word with no parameter to a literal substitution, if any.
fn symbol_word(word: &str) -> Option<&'static str> {
    Some(match word {
        "par" | "line" => "\n",
        "tab" => "\t",
        "lquote" => "\u{2018}",
        "rquote" => "\u{2019}",
        "ldblquote" => "\u{201C}",
        "rdblquote" => "\u{201D}",
        "bullet" => "\u{2022}",
        "endash" => "\u{2013}",
        "emdash" => "\u{2014}",
        "emspace" | "enspace" => " ",
        "~" => "\u{00A0}", // non-breaking space (control symbol handled separately)
        _ => return None,
    })
}

fn extract(rtf: &str, html_mode: bool) -> String {
    let bytes = rtf.as_bytes();
    let mut i = 0usize;
    let mut out = String::new();
    let mut stack: Vec<GroupState> = vec![GroupState {
        htmlrtf: false,
        ignore: false,
        htmltag: false,
    }];
    // Unicode fallback character skip count (\uc), inherited; default 1.
    let mut uc: i32 = 1;

    // Whether output is currently suppressed.
    fn suppressed(s: &GroupState) -> bool {
        // \*\htmltag content is always emitted (it is the literal HTML); other
        // content is dropped while \htmlrtf is active or inside an ignorable
        // destination.
        if s.htmltag {
            false
        } else {
            s.htmlrtf || s.ignore
        }
    }

    while i < bytes.len() {
        let c = bytes[i];
        match c {
            b'{' => {
                let parent = stack.last().unwrap().clone();
                stack.push(GroupState {
                    htmlrtf: parent.htmlrtf,
                    ignore: parent.ignore,
                    htmltag: false,
                });
                i += 1;
            }
            b'}' => {
                if stack.len() > 1 {
                    stack.pop();
                }
                i += 1;
            }
            b'\\' => {
                // Control word, control symbol, or escaped char.
                if i + 1 >= bytes.len() {
                    i += 1;
                    continue;
                }
                let n = bytes[i + 1];
                if n == b'\\' || n == b'{' || n == b'}' {
                    // Escaped literal character.
                    if !suppressed(stack.last().unwrap()) {
                        out.push(n as char);
                    }
                    i += 2;
                    continue;
                }
                if n == b'*' {
                    // Ignorable-destination marker; the following control word
                    // decides. Mark the current group ignorable unless it is a
                    // recognized destination we want (htmltag handled below).
                    stack.last_mut().unwrap().ignore = true;
                    i += 2;
                    continue;
                }
                if n == b'\'' {
                    // Hex byte \'hh — decode via Windows-1252.
                    if i + 3 < bytes.len() {
                        let hex = &rtf[i + 2..i + 4];
                        if let Ok(b) = u8::from_str_radix(hex, 16) {
                            if !suppressed(stack.last().unwrap()) {
                                out.push(cp1252(b));
                            }
                        }
                        i += 4;
                    } else {
                        i += 2;
                    }
                    continue;
                }
                if !n.is_ascii_alphabetic() {
                    // Other control symbol (e.g. \~, \-). Emit a couple useful ones.
                    if n == b'~' && !suppressed(stack.last().unwrap()) {
                        out.push('\u{00A0}');
                    }
                    i += 2;
                    continue;
                }
                // Control word: letters then optional signed number.
                let start = i + 1;
                let mut j = start;
                while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                    j += 1;
                }
                let word = &rtf[start..j];
                // Optional numeric parameter.
                let mut param: Option<i32> = None;
                let mut k = j;
                if k < bytes.len() && (bytes[k] == b'-' || bytes[k].is_ascii_digit()) {
                    let num_start = k;
                    if bytes[k] == b'-' {
                        k += 1;
                    }
                    while k < bytes.len() && bytes[k].is_ascii_digit() {
                        k += 1;
                    }
                    param = rtf[num_start..k].parse().ok();
                }
                // A single trailing space is the delimiter and is consumed.
                let mut next = k;
                if next < bytes.len() && bytes[next] == b' ' {
                    next += 1;
                }

                apply_control(word, param, &mut stack, &mut uc, &mut out, html_mode, &mut i, next, bytes, rtf);
                continue;
            }
            b'\r' | b'\n' => {
                // Raw line breaks in RTF are not content.
                i += 1;
            }
            _ => {
                if !suppressed(stack.last().unwrap()) {
                    // Append this UTF-8 char as-is.
                    let ch_len = utf8_len(c);
                    let end = (i + ch_len).min(bytes.len());
                    out.push_str(&rtf[i..end]);
                    i = end;
                } else {
                    i += 1;
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn apply_control(
    word: &str,
    param: Option<i32>,
    stack: &mut [GroupState],
    uc: &mut i32,
    out: &mut String,
    _html_mode: bool,
    i: &mut usize,
    next: usize,
    bytes: &[u8],
    rtf: &str,
) {
    match word {
        "htmlrtf" => {
            // \htmlrtf or \htmlrtf1 enables suppression; \htmlrtf0 disables it.
            stack.last_mut().unwrap().htmlrtf = param != Some(0);
            *i = next;
        }
        "htmltag" => {
            // Literal HTML destination: emit its text even under \htmlrtf.
            let cur = stack.last_mut().unwrap();
            cur.htmltag = true;
            cur.ignore = false;
            *i = next;
        }
        "uc" => {
            if let Some(p) = param {
                *uc = p;
            }
            *i = next;
        }
        "u" => {
            // Unicode code point (signed 16-bit), followed by `uc` fallback chars.
            let suppress = suppressed_ref(stack.last().unwrap());
            if let Some(p) = param {
                let cp = if p < 0 { (p + 65536) as u32 } else { p as u32 };
                if let Some(ch) = char::from_u32(cp) {
                    if !suppress {
                        out.push(ch);
                    }
                }
            }
            // Skip the next `uc` fallback characters.
            let mut skip = *uc;
            let mut p = next;
            while skip > 0 && p < bytes.len() {
                if bytes[p] == b'\\' && p + 1 < bytes.len() && bytes[p + 1] == b'\'' {
                    p += 4; // a \'hh fallback
                } else {
                    p += utf8_len(bytes[p]);
                }
                skip -= 1;
            }
            *i = p;
        }
        _ => {
            if let Some(sub) = symbol_word(word) {
                if !suppressed_ref(stack.last().unwrap()) {
                    out.push_str(sub);
                }
            }
            // Unknown control words produce no output; ignorable destinations
            // (set by a preceding \*) keep their group's content suppressed.
            let _ = rtf;
            *i = next;
        }
    }
}

fn suppressed_ref(s: &GroupState) -> bool {
    if s.htmltag {
        false
    } else {
        s.htmlrtf || s.ignore
    }
}

/// Length in bytes of the UTF-8 sequence whose lead byte is `b`.
fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

/// Decode a single Windows-1252 byte to a `char`.
fn cp1252(b: u8) -> char {
    // 0x80-0x9F is the part of CP1252 that differs from Latin-1.
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    if (0x80..=0x9F).contains(&b) {
        HIGH[(b - 0x80) as usize]
    } else {
        b as char
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_rtf_to_text() {
        let rtf = r"{\rtf1\ansi\deff0 Hello\par world\par}";
        let b = to_body(rtf).unwrap();
        assert!(!b.is_html);
        assert_eq!(b.content.trim(), "Hello\nworld");
    }

    #[test]
    fn ignorable_destination_dropped() {
        let rtf = r"{\rtf1\ansi {\*\generator Riched20}Body text\par}";
        let b = to_body(rtf).unwrap();
        assert!(b.content.contains("Body text"));
        assert!(!b.content.contains("Riched20"));
    }

    #[test]
    fn hex_escape_decoded_cp1252() {
        // \'e9 is 'é' in Windows-1252.
        let rtf = r"{\rtf1\ansi caf\'e9\par}";
        let b = to_body(rtf).unwrap();
        assert!(b.content.contains("caf\u{00E9}"));
    }

    #[test]
    fn encapsulated_html_reconstructed() {
        // Minimal MS-OXRTFEX-style encapsulated HTML: RTF-only markup is hidden
        // by \htmlrtf, and the real HTML lives in \*\htmltag destinations and as
        // literal text while \htmlrtf is off.
        let rtf = concat!(
            r"{\rtf1\ansi\fromhtml1 ",
            r"{\*\htmltag <html><body>}",
            r"\htmlrtf {\f0 hidden rtf}\htmlrtf0 ",
            r"Visible text",
            r"{\*\htmltag </body></html>}",
            r"}"
        );
        let b = to_body(rtf).unwrap();
        assert!(b.is_html);
        assert!(b.content.contains("<html><body>"), "got: {}", b.content);
        assert!(b.content.contains("Visible text"), "got: {}", b.content);
        assert!(b.content.contains("</body></html>"));
        assert!(!b.content.contains("hidden rtf"), "got: {}", b.content);
    }

    #[test]
    fn empty_rtf_yields_none() {
        assert!(to_body(r"{\rtf1\ansi\par}").is_none() || to_body(r"{\rtf1}").is_none());
    }
}
