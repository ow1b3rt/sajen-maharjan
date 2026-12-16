const QUERY_CAP: usize = 1024;
const RECORD_CAP: usize = 65_536;
static mut QUERY: [u8; QUERY_CAP] = [0; QUERY_CAP];
static mut RECORD: [u8; RECORD_CAP] = [0; RECORD_CAP];

#[unsafe(no_mangle)]
pub extern "C" fn query_ptr() -> *mut u8 {
    (&raw mut QUERY).cast()
}
#[unsafe(no_mangle)]
pub extern "C" fn record_ptr() -> *mut u8 {
    (&raw mut RECORD).cast()
}

fn score(query: &str, record: &str) -> i32 {
    let mut query = query.split('\0');
    let (terms, kind, topic, category) = (
        query.next().unwrap_or(""),
        query.next().unwrap_or(""),
        query.next().unwrap_or(""),
        query.next().unwrap_or(""),
    );
    let mut fields = record.split('\0');
    let (record_kind, topics, labels, title, summary, keywords, body) = (
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
        fields.next().unwrap_or(""),
    );
    if (!kind.is_empty() && kind != record_kind)
        || (!topic.is_empty() && !topics.split('\u{1f}').any(|t| t == topic))
        || (!category.is_empty() && !labels.split('\u{1f}').any(|l| l == category))
    {
        return -1;
    }
    let mut total = 0;
    for token in terms.split_whitespace().take(32) {
        let value = if title == token {
            22
        } else if title.contains(token) {
            11
        } else if keywords.contains(token) {
            7
        } else if summary.contains(token) {
            5
        } else if body.contains(token) {
            2
        } else {
            return -1;
        };
        total += value;
    }
    total
}

#[unsafe(no_mangle)]
pub extern "C" fn rank(query_len: usize, record_len: usize) -> i32 {
    if query_len > QUERY_CAP || record_len > RECORD_CAP {
        return -1;
    }
    // The host owns transfers. Both byte ranges are inside fixed storage.
    let (query, record) = unsafe {
        (
            std::slice::from_raw_parts((&raw const QUERY).cast(), query_len),
            std::slice::from_raw_parts((&raw const RECORD).cast(), record_len),
        )
    };
    match (std::str::from_utf8(query), std::str::from_utf8(record)) {
        (Ok(query), Ok(record)) => score(query, record),
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rankings_and_filters() {
        let record =
            "projects\0dsp\u{1f}audio\0prototype\0neural speech\0sound filtering\0dsp\0microphones";
        assert_eq!(
            score("speech microphones\0projects\0audio\0prototype", record),
            13
        );
        assert_eq!(score("speech\0lab\0\0", record), -1);
        assert_eq!(score("speech missing\0\0\0", record), -1);
        assert_eq!(rank(QUERY_CAP + 1, 0), -1);
    }
}
