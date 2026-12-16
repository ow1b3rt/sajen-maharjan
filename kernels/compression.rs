const CAP: usize = 16_384;
static mut INPUT: [u8; CAP] = [0; CAP];
static mut OUTPUT: [u8; CAP * 2] = [0; CAP * 2];

#[unsafe(no_mangle)]
pub extern "C" fn input() -> *mut u8 {
    (&raw mut INPUT).cast()
}
#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    (&raw const OUTPUT).cast()
}

fn encode(input: &[u8], output: &mut [u8]) -> usize {
    let (mut i, mut written) = (0, 0);
    while i < input.len() {
        let byte = input[i];
        let mut count = 1;
        while count < 255 && input.get(i + count) == Some(&byte) {
            count += 1;
        }
        output[written] = count as u8;
        output[written + 1] = byte;
        i += count;
        written += 2;
    }
    written
}
fn matches_decoding(input: &[u8], encoded: &[u8]) -> bool {
    let mut offset = 0;
    let mut pairs = encoded.chunks_exact(2);
    if !pairs.remainder().is_empty() {
        return false;
    }
    pairs.all(|pair| {
        if pair[0] == 0 {
            return false;
        }
        let end = offset + usize::from(pair[0]);
        let result = input
            .get(offset..end)
            .is_some_and(|run| run.iter().all(|&b| b == pair[1]));
        offset = end;
        result
    }) && offset == input.len()
}

fn encode_blocks(mut input: &[u8], output: &mut [u8]) -> usize {
    fn run(input: &[u8]) -> usize {
        input
            .iter()
            .take(130)
            .take_while(|&&byte| byte == input[0])
            .count()
    }

    let mut written = 0;
    while !input.is_empty() {
        let count = run(input);
        if count >= 3 {
            output[written..written + 2].copy_from_slice(&[(count + 125) as u8, input[0]]);
            written += 2;
            input = &input[count..];
        } else {
            let mut count = 1;
            while count < input.len().min(128) && run(&input[count..]) < 3 {
                count += 1;
            }
            output[written] = (count - 1) as u8;
            output[written + 1..written + 1 + count].copy_from_slice(&input[..count]);
            written += 1 + count;
            input = &input[count..];
        }
    }
    written
}

fn matches_blocks(mut input: &[u8], mut encoded: &[u8]) -> bool {
    while let Some((&tag, remainder)) = encoded.split_first() {
        let repeat = tag >= 128;
        let count = if repeat {
            usize::from(tag) - 125
        } else {
            usize::from(tag) + 1
        };
        let encoded_count = if repeat { 1 } else { count };
        let Some((expected, next_input)) = input.split_at_checked(count) else {
            return false;
        };
        let Some((data, next_encoded)) = remainder.split_at_checked(encoded_count) else {
            return false;
        };
        if repeat && expected.iter().any(|&byte| byte != data[0]) || !repeat && expected != data {
            return false;
        }
        input = next_input;
        encoded = next_encoded;
    }
    input.is_empty()
}

#[unsafe(no_mangle)]
pub extern "C" fn compress(len: usize, format: u32) -> i32 {
    if len > CAP || format > 1 {
        return -1;
    }
    // Input and output are separate fixed buffers with no asynchronous host access.
    let (input, output) = unsafe {
        (
            std::slice::from_raw_parts((&raw const INPUT).cast(), len),
            std::slice::from_raw_parts_mut((&raw mut OUTPUT).cast(), CAP * 2),
        )
    };
    let (written, matches) = if format == 0 {
        let size = encode(input, output);
        (size, matches_decoding(input, &output[..size]))
    } else {
        let size = encode_blocks(input, output);
        (size, matches_blocks(input, &output[..size]))
    };
    if matches { written as i32 } else { -1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut buffer = [0; 1024];
        let n = encode(b"AAAABBC", &mut buffer);
        assert_eq!(&buffer[..n], &[4, b'A', 2, b'B', 1, b'C']);
        let source = [b'x'; 256];
        let n = encode(&source, &mut buffer);
        assert_eq!(&buffer[..n], &[255, b'x', 1, b'x']);
        assert!(matches_decoding(&source, &buffer[..n]));
        assert!(!matches_decoding(b"x", &[0, b'x']));
        assert_eq!(encode(b"", &mut buffer), 0);
        assert_eq!(compress(CAP + 1, 0), -1);
    }

    #[test]
    fn literal_and_repeat_blocks() {
        let mut buffer = [0; CAP * 2];
        let source = b"AAAABBC";
        let n = encode_blocks(source, &mut buffer);
        assert_eq!(&buffer[..n], &[129, b'A', 2, b'B', b'B', b'C']);
        assert!(matches_blocks(source, &buffer[..n]));
        assert!(!matches_blocks(source, &buffer[..n - 1]));
        let alternating: Vec<_> = b"AB".iter().copied().cycle().take(CAP).collect();
        let n = encode_blocks(&alternating, &mut buffer);
        assert_eq!(n, CAP + CAP / 128);
        assert!(matches_blocks(&alternating, &buffer[..n]));
        let repeated = [42; 131];
        let n = encode_blocks(&repeated, &mut buffer);
        assert_eq!(&buffer[..n], &[255, 42, 0, 42]);
        assert!(matches_blocks(&repeated, &buffer[..n]));
        assert_eq!(encode_blocks(b"", &mut buffer), 0);
        assert_eq!(compress(CAP + 1, 1), -1);
    }
}
