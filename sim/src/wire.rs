// Each snapshot stands alone so a slow browser can skip any number of frames.
// The zlib wrapper adds a checksum for six bytes per snapshot.
const MAX_JSON: usize = 8 * 1024 * 1024;

pub fn compress(json: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(json, 3)
}

pub fn inflate(frame: &[u8]) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(frame, MAX_JSON).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_corruption_and_truncation() {
        let mut frame = compress(b"snapshot");
        assert!(inflate(&frame[..frame.len() - 1]).is_none());
        *frame.last_mut().unwrap() ^= 1;
        assert!(inflate(&frame).is_none());
    }

    #[test]
    fn rejects_oversized_output() {
        assert!(inflate(&compress(&vec![0; MAX_JSON + 1])).is_none());
    }
}
