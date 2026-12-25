// Snapshots on the wire. Every couple of seconds a whole one (a "key") goes out. The ones
// between say only what differs from the key, never from each other, so a slow browser can
// skip any number of them. All browsers in a room get the same bytes.
use miniz_oxide::deflate::core::{self as deflate, CompressorOxide, TDEFLFlush};
use miniz_oxide::inflate::{TINFLStatus, core as inflate_core};

const MAX_JSON: usize = 8 * 1024 * 1024;
/// How hard to squeeze. Each snapshot is squeezed once for everyone.
const LEVEL: u8 = 6;
/// First byte of a message. The key's number follows, and in a difference the JSON's length.
const KEY: u8 = b'K';
const DIFF: u8 = b'D';
const HEAD: usize = 6;

pub fn compress(json: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(json, LEVEL)
}

pub fn inflate(frame: &[u8]) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(frame, MAX_JSON).ok()
}

/// A whole snapshot that later ones refer to by number.
pub fn key(json: &[u8], number: u8) -> Vec<u8> {
    [&[KEY, number], compress(json).as_slice()].concat()
}

/// Says what later snapshots add to a key that both sides know.
pub struct Writer {
    /// Has read the key already, so it can point back at it. Each difference starts from
    /// a copy: reading the key again would take as long as the difference itself.
    primed: CompressorOxide,
    number: u8,
    room: usize,
}
impl Writer {
    pub fn new(key: &[u8], number: u8) -> Self {
        let flags = deflate::create_comp_flags_from_zip_params(LEVEL.into(), 0, 0);
        let mut primed = CompressorOxide::new(flags);
        // What comes out is thrown away.
        squeeze(&mut primed, key, TDEFLFlush::Sync, &mut Vec::new());
        Self {
            primed,
            number,
            room: key.len() / 8,
        }
    }
    pub fn diff(&self, json: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD + self.room);
        out.extend([DIFF, self.number]);
        out.extend((json.len() as u32).to_le_bytes());
        squeeze(&mut self.primed.clone(), json, TDEFLFlush::Finish, &mut out);
        out
    }
}
fn squeeze(c: &mut CompressorOxide, data: &[u8], flush: TDEFLFlush, out: &mut Vec<u8>) {
    deflate::compress_to_output(c, data, flush, |bytes| {
        out.extend_from_slice(bytes);
        true
    });
}

/// The browser's side: remembers the latest key.
#[derive(Default)]
pub struct Reader {
    key: Vec<u8>,
    number: u8,
}
impl Reader {
    /// The JSON of a snapshot. None when it is damaged or its key never arrived.
    pub fn read(&mut self, frame: &[u8]) -> Option<Vec<u8>> {
        if let [KEY, number, whole @ ..] = frame {
            self.key = inflate(whole)?;
            self.number = *number;
            return Some(self.key.clone());
        }
        let size = u32::from_le_bytes(frame.get(2..HEAD)?.try_into().ok()?) as usize;
        let ours = frame[..2] == [DIFF, self.number] && !self.key.is_empty();
        if !ours || size > MAX_JSON {
            return None;
        }
        let start = self.key.len();
        let mut out = vec![0; start + size];
        out[..start].copy_from_slice(&self.key);
        let (status, _, wrote) = inflate_core::decompress(
            &mut inflate_core::DecompressorOxide::new(),
            &frame[HEAD..],
            &mut out,
            start,
            inflate_core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        );
        (status == TINFLStatus::Done && wrote == size).then(|| out.split_off(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// JSON-like text of about `n` bytes that does not repeat much.
    fn text(n: usize, mut x: u32) -> Vec<u8> {
        let mut out = Vec::new();
        while out.len() < n {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            out.extend(format!("{{\"p\":{}}},", x >> 12).bytes());
        }
        out
    }

    #[test]
    fn differences_restore_the_snapshot_and_are_small() {
        // Below, near and far beyond the 32 KB that a difference can look back.
        for n in [200, 20_000, 32_768, 90_000] {
            let old = text(n, 7);
            let mut new = old.clone();
            new[n / 2] ^= 1;
            new.extend(b"more");
            let mut r = Reader::default();
            assert_eq!(r.read(&key(&old, 68)).unwrap(), old);
            let d = Writer::new(&old, 68).diff(&new);
            // Earlier differences leave no trace in later ones.
            let w = Writer::new(&old, 68);
            w.diff(b"something else");
            assert_eq!(w.diff(&new), d);
            // Skipped and repeated ones do not matter.
            assert_eq!(r.read(&d).unwrap(), new);
            assert_eq!(r.read(&d).unwrap(), new);
            if n <= 20_000 {
                assert!(d.len() < 40 + n / 100, "{} of {n}", d.len());
            }
        }
    }

    #[test]
    fn rejects_what_it_cannot_read() {
        let mut r = Reader::default();
        let d = Writer::new(b"snapshot one", 3).diff(b"snapshot two");
        assert!(r.read(&d).is_none(), "no key yet");
        r.read(&key(b"snapshot one", 3)).unwrap();
        assert!(r.read(&d).is_some());
        for n in 0..d.len() {
            assert!(r.read(&d[..n]).is_none(), "cut at {n}");
        }
        assert!(
            r.read(&Writer::new(b"snapshot one", 4).diff(b"x"))
                .is_none(),
            "other key"
        );
        let mut huge = d.clone();
        huge[2..6].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(r.read(&huge).is_none());
        let mut bad = key(b"snapshot one", 3);
        *bad.last_mut().unwrap() ^= 1;
        assert!(r.read(&bad).is_none());
    }

    #[test]
    fn rejects_oversized_output() {
        assert!(inflate(&compress(&vec![0; MAX_JSON + 1])).is_none());
    }
}
