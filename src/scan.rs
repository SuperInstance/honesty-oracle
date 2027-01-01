//! Lexical scanners. No third-party regex crate.

/// ASCII-lowercase copy.
pub fn lower(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// Case-insensitive contains.
pub fn contains_ci(hay: &str, needle: &str) -> bool {
    lower(hay).contains(&lower(needle))
}

/// Parse an unsigned integer that may contain comma thousands separators.
pub fn parse_u64_commas(s: &str) -> Option<u64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let mut n: u64 = 0;
    let mut digits = 0u32;
    for c in t.chars() {
        if c == ',' {
            continue;
        }
        let d = c.to_digit(10)?;
        n = n.checked_mul(10)?.checked_add(u64::from(d))?;
        digits += 1;
    }
    if digits == 0 {
        None
    } else {
        Some(n)
    }
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Find `key = NUMBER` or `key=NUMBER` on a line, case-insensitive key.
pub fn find_assign(line: &str, key: &str) -> Option<u64> {
    let l = lower(line);
    let k = lower(key);
    let mut start = 0;
    while let Some(rel) = l[start..].find(&k) {
        let at = start + rel;
        let after_key = at + k.len();
        let rest = l[after_key..].trim_start();
        if let Some(stripped) = rest.strip_prefix('=') {
            let num: String = stripped
                .trim_start()
                .chars()
                .take_while(|c| is_digit(*c) || *c == ',')
                .collect();
            if let Some(n) = parse_u64_commas(&num) {
                return Some(n);
            }
        }
        start = at + 1;
    }
    None
}

/// True when `n` appears in `text` with or without comma grouping.
pub fn contains_count(text: &str, n: u64) -> bool {
    let plain = n.to_string();
    if text.contains(&plain) {
        return true;
    }
    let grouped = group_commas(n);
    grouped != plain && text.contains(&grouped)
}

/// Format `n` with comma thousands separators.
pub fn group_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

/// True when the text names a denominator: N/N, N of N, n = N, or a
/// comma-grouped thousands count.
pub fn has_denominator(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_digit() || chars[i] == ',') {
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            // comma-grouped thousands
            if token.contains(',') && parse_u64_commas(&token).is_some() {
                return true;
            }
            // skip spaces
            let mut j = i;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            if j < n && chars[j] == '/' {
                j += 1;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < n && chars[j].is_ascii_digit() {
                    return true;
                }
            }
            // "N of N"
            if j + 2 < n {
                let of: String = chars[j..].iter().take(2).collect();
                if of.eq_ignore_ascii_case("of")
                    && (j + 2 == n || !chars[j + 2].is_ascii_alphabetic())
                {
                    let mut k = j + 2;
                    while k < n && chars[k].is_whitespace() {
                        k += 1;
                    }
                    if k < n && chars[k].is_ascii_digit() {
                        return true;
                    }
                }
            }
            continue;
        }
        i += 1;
    }
    // n = NUMBER
    let l = lower(text);
    let mut search = 0;
    while let Some(rel) = l[search..].find('n') {
        let at = search + rel;
        let before_ok = at == 0 || !l.as_bytes()[at - 1].is_ascii_alphanumeric();
        let after = &l[at + 1..];
        let trimmed = after.trim_start();
        if before_ok {
            if let Some(rest) = trimmed.strip_prefix('=') {
                let rest = rest.trim_start();
                if rest
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false)
                {
                    return true;
                }
            }
        }
        search = at + 1;
    }
    false
}

/// True when the text publishes a percent.
pub fn has_percent(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    for i in 0..chars.len() {
        if chars[i] == '%' {
            let mut j = i;
            while j > 0 && chars[j - 1].is_whitespace() {
                j -= 1;
            }
            if j > 0 && (chars[j - 1].is_ascii_digit() || chars[j - 1] == '.') {
                return true;
            }
        }
    }
    false
}

/// Success adjectives named by the prototype adapter.
pub fn has_success_adjective(text: &str) -> bool {
    let l = lower(text);
    l.contains("certified")
        || l.contains("exactness")
        || l.contains("0 violations")
        || has_percent(text) && (l.contains("100%") || l.contains("100.000%"))
        || l.contains("100 %")
}

/// Failure words named by the prototype adapter.
pub fn has_failure_word(text: &str) -> bool {
    let l = lower(text);
    l.contains("violation")
        || l.contains("mismatch")
        || l.contains("false accept")
        || l.contains("undetected")
        || l.contains("drift")
        || l.contains("tamper")
        || l.contains("rejected")
}

/// Split markdown into paragraphs on blank lines.
pub fn paragraphs(text: &str) -> Vec<&str> {
    text.split("\n\n").collect()
}

/// Find `N/N` or `N / N` with optional commas. Returns (num, den) pairs.
pub fn slash_pairs(text: &str) -> Vec<(u64, u64)> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_digit() || chars[i] == ',') {
                i += 1;
            }
            let left: String = chars[start..i].iter().collect();
            let mut j = i;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            if j < n && chars[j] == '/' {
                j += 1;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                let rstart = j;
                while j < n && (chars[j].is_ascii_digit() || chars[j] == ',') {
                    j += 1;
                }
                if j > rstart {
                    let right: String = chars[rstart..j].iter().collect();
                    if let (Some(a), Some(b)) = (parse_u64_commas(&left), parse_u64_commas(&right))
                    {
                        out.push((a, b));
                    }
                }
            }
            continue;
        }
        i += 1;
    }
    out
}

/// Find `N of N` pairs.
pub fn of_pairs(text: &str) -> Vec<(u64, u64)> {
    let l = lower(text);
    let chars: Vec<char> = l.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_digit() || chars[i] == ',') {
                i += 1;
            }
            let left: String = chars[start..i].iter().collect();
            let mut j = i;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            if j + 2 <= n {
                let of: String = chars[j..j + 2].iter().collect();
                if of == "of" && (j + 2 == n || !chars[j + 2].is_ascii_alphabetic()) {
                    let mut k = j + 2;
                    while k < n && chars[k].is_whitespace() {
                        k += 1;
                    }
                    let rstart = k;
                    while k < n && (chars[k].is_ascii_digit() || chars[k] == ',') {
                        k += 1;
                    }
                    if k > rstart {
                        let right: String = chars[rstart..k].iter().collect();
                        if let (Some(a), Some(b)) =
                            (parse_u64_commas(&left), parse_u64_commas(&right))
                        {
                            out.push((a, b));
                        }
                    }
                }
            }
            continue;
        }
        i += 1;
    }
    out
}

/// First unsigned integer after a case-insensitive needle.
pub fn number_after(text: &str, needle: &str) -> Option<u64> {
    let l = lower(text);
    let n = lower(needle);
    let at = l.find(&n)?;
    let rest = &text[at + needle.len()..];
    let mut started = false;
    let mut buf = String::new();
    for c in rest.chars() {
        if c.is_ascii_digit() || (started && c == ',') {
            started = true;
            buf.push(c);
        } else if started {
            break;
        }
    }
    parse_u64_commas(&buf)
}
