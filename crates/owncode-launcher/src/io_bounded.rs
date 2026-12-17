//! Bounded stream collector that drains pipes completely to EOF without deadlocking children.

use std::io::Read;
use std::thread::{self, JoinHandle};

/// Captured stream output with a hard retention ceiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedStreamOutput {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

/// Background reader handle draining one child output pipe.
#[derive(Debug)]
pub struct BoundedCollector {
    handle: JoinHandle<std::io::Result<BoundedStreamOutput>>,
}

impl BoundedCollector {
    /// Spawns a reader thread that retains up to `max_bytes` and drains the remainder to EOF.
    pub fn spawn<R>(mut reader: R, max_bytes: usize) -> Self
    where
        R: Read + Send + 'static,
    {
        let handle = thread::spawn(move || {
            let mut retained = Vec::new();
            let mut truncated = false;
            let mut buf = [0u8; 8192];

            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let remaining = max_bytes.saturating_sub(retained.len());
                        if remaining > 0 {
                            let to_copy = n.min(remaining);
                            retained.extend_from_slice(&buf[..to_copy]);
                            if to_copy < n {
                                truncated = true;
                            }
                        } else {
                            truncated = true;
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(err) => return Err(err),
                }
            }

            Ok(BoundedStreamOutput {
                bytes: retained,
                truncated,
            })
        });

        Self { handle }
    }

    /// Joins the reader thread and returns the bounded output.
    pub fn finish(self) -> BoundedStreamOutput {
        match self.handle.join() {
            Ok(Ok(out)) => out,
            Ok(Err(_)) | Err(_) => BoundedStreamOutput {
                bytes: Vec::new(),
                truncated: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn retains_exact_prefix_and_marks_truncated() {
        let data = vec![b'x'; 20_000];
        let collector = BoundedCollector::spawn(Cursor::new(data), 4096);
        let out = collector.finish();
        assert_eq!(out.bytes.len(), 4096);
        assert!(out.truncated);
    }

    #[test]
    fn exact_limit_is_not_truncated() {
        let data = vec![b'y'; 4096];
        let collector = BoundedCollector::spawn(Cursor::new(data), 4096);
        let out = collector.finish();
        assert_eq!(out.bytes.len(), 4096);
        assert!(!out.truncated);
    }
}
