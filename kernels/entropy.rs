const CAP: usize = 16_384;
static mut INPUT: [u8; CAP] = [0; CAP];
static mut COUNTS: [u32; 256] = [0; 256];

#[unsafe(no_mangle)]
pub extern "C" fn input() -> *mut u8 {
    (&raw mut INPUT).cast()
}

fn frequencies(bytes: &[u8]) -> [u32; 256] {
    let mut counts = [0; 256];
    for &byte in bytes {
        counts[byte as usize] += 1;
    }
    counts
}
fn entropy(counts: &[u32; 256], len: usize) -> f64 {
    if len == 0 {
        return 0.;
    }
    counts
        .iter()
        .filter(|&&n| n > 0)
        .map(|&n| {
            let p = f64::from(n) / len as f64;
            -p * p.log2()
        })
        .sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn analyze(len: usize) -> f64 {
    if len > CAP {
        return f64::NAN;
    }
    // The JS host writes this fixed buffer between synchronous calls.
    let bytes = unsafe { std::slice::from_raw_parts((&raw const INPUT).cast(), len) };
    let counts = frequencies(bytes);
    unsafe {
        (&raw mut COUNTS).write(counts);
    }
    entropy(&counts, len)
}
#[unsafe(no_mangle)]
pub extern "C" fn count(byte: usize) -> u32 {
    if byte >= 256 {
        return 0;
    }
    unsafe { (&raw const COUNTS).cast::<u32>().add(byte).read() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shannon_limits() {
        assert_eq!(entropy(&frequencies(b"aaaa"), 4), 0.);
        assert_eq!(entropy(&frequencies(b"abcd"), 4), 2.);
        assert_eq!(entropy(&frequencies(b""), 0), 0.);
        assert!(analyze(CAP + 1).is_nan());
    }
}
