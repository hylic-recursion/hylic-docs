//! `cargo run --release --example zip -- <folder> <threads> > folder.zip`

use std::io::{self, Write, stdout};
use std::time::Instant;

struct Timed<W>(W, Instant, bool);

impl<W: Write> Write for Timed<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !std::mem::replace(&mut self.2, true) {
            eprintln!("first bytes after {:?}", self.1.elapsed());
        }
        self.0.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

fn main() -> io::Result<()> {
    let usage = || io::Error::other("zip <folder> <threads>");
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or_else(usage)?;
    let threads = args.next().and_then(|n| n.parse().ok()).ok_or_else(usage)?;
    let mut out = Timed(stdout().lock(), Instant::now(), false);
    hylic_docs::cookbook::streaming::zip(folder.as_ref(), threads, &mut out)?;
    eprintln!("done after {:?}", out.1.elapsed());
    Ok(())
}
