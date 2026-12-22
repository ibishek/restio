//! Bounded live SSE preview. The complete response follows the normal body path.
use crate::models::StreamChunk;
use tauri::ipc::Channel;

const PREVIEW_BYTES: usize = 2 * 1024 * 1024;
const PREVIEW_CHUNKS: usize = 4096;
const SNIFF_BYTES: usize = 8192;

#[derive(Default)]
pub(super) struct Preview {
    pub declared: bool,
    pending: Vec<u8>,
    bytes: usize,
    index: usize,
    stopped: bool,
}

impl Preview {
    pub fn new(content_type: &str) -> Self {
        Self {
            declared: content_type.starts_with("text/event-stream"),
            ..Self::default()
        }
    }

    pub fn send(&mut self, channel: &Channel<StreamChunk>, chunk: &[u8], elapsed_ms: u64) {
        if let Some(event) = self.next(chunk, elapsed_ms) {
            if channel.send(event).is_err() {
                self.stopped = true;
            }
        }
    }

    fn next(&mut self, chunk: &[u8], elapsed_ms: u64) -> Option<StreamChunk> {
        if self.stopped {
            return None;
        }
        if self.index >= PREVIEW_CHUNKS || chunk.len() > PREVIEW_BYTES - self.bytes {
            self.stopped = true;
            return Some(StreamChunk {
                index: self.index,
                text: String::new(),
                bytes: 0,
                elapsed_ms,
                truncated: true,
            });
        }
        self.bytes += chunk.len();
        if !self.declared {
            // Some services return SSE as text/plain. Stop looking after a short prefix.
            let n = chunk.len().min(SNIFF_BYTES - self.pending.len());
            self.pending.extend_from_slice(&chunk[..n]);
            if !self.pending.split(|b| *b == b'\n').any(|line| {
                line.starts_with(b"data:") || line.starts_with(b"event:") || line.starts_with(b":")
            }) {
                self.stopped = self.pending.len() >= SNIFF_BYTES;
                return None;
            }
            self.declared = true;
            self.pending.extend_from_slice(&chunk[n..]);
        } else {
            self.pending.extend_from_slice(chunk);
        }

        // Keep incomplete UTF-8 code points for the next network chunk.
        let len = match std::str::from_utf8(&self.pending) {
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            _ => self.pending.len(),
        };
        if len == 0 {
            return None;
        }
        let text = String::from_utf8_lossy(&self.pending[..len]).into_owned();
        self.pending.drain(..len);
        let index = self.index;
        self.index += 1;
        Some(StreamChunk {
            index,
            text,
            elapsed_ms,
            bytes: len,
            truncated: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_split_signatures_and_preserves_split_unicode() {
        let mut preview = Preview::new("text/plain");
        assert!(preview.next(b"dat", 1).is_none());
        let first = preview.next(b"a: \xf0\x9f", 2).unwrap();
        let second = preview.next(b"\x98\x80\n\n", 3).unwrap();
        assert_eq!(first.text + &second.text, "data: 😀\n\n");
        assert_eq!(first.bytes + second.bytes, 12);
    }

    #[test]
    fn ignores_non_streams_and_signals_limits_only_once() {
        let mut preview = Preview::new("application/json");
        assert!(preview.next(&vec![b'x'; SNIFF_BYTES], 0).is_none());
        assert!(preview.next(b"data: late", 1).is_none());
        let mut preview = Preview::new("text/event-stream");
        for _ in 0..PREVIEW_CHUNKS {
            assert!(!preview.next(b"x", 0).unwrap().truncated);
        }
        assert!(preview.next(b"x", 0).unwrap().truncated);
        assert!(preview.next(b"x", 0).is_none());
        let mut preview = Preview::new("text/event-stream");
        assert!(
            preview
                .next(&vec![b'x'; PREVIEW_BYTES + 1], 0)
                .unwrap()
                .truncated
        );
        assert!(preview.pending.is_empty());
    }
}
