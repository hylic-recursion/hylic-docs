//! A computation that writes while it runs, over the public API of hylic.

use hylic::prelude::*;
use std::panic::resume_unwind;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::{iter, thread};

// ANCHOR: writing
/// An algebra that also writes, before and after its children do.
pub trait Writing<N> {
    type Item;
    type Heap;
    type Out;
    fn open(&self, node: &N, write: &mut dyn FnMut(Self::Item)) -> Self::Heap;
    fn accumulate(&self, heap: &mut Self::Heap, result: Self::Out);
    fn close(&self, heap: Self::Heap, write: &mut dyn FnMut(Self::Item)) -> Self::Out;
}
// ANCHOR_END: writing

// ANCHOR: place
/// A place in the output. It ends when its last sender is dropped.
pub type Place<O> = Sender<Piece<O>>;

pub enum Piece<O> {
    Written(Vec<O>),
    /// A place within this one, at this point.
    Within(Receiver<Piece<O>>),
}

/// The output in order, as it comes.
pub fn read<O>(output: Receiver<Piece<O>>) -> impl Iterator<Item = O> {
    let mut within = vec![output];
    let pieces = iter::from_fn(move || {
        loop {
            match within.last()?.recv() {
                Ok(Piece::Written(items)) => return Some(items),
                Ok(Piece::Within(place)) => within.push(place),
                Err(_) => _ = within.pop(),
            }
        }
    });
    pieces.flatten()
}
// ANCHOR_END: place

// ANCHOR: places
/// A node, and its place in the output. Without one, its output goes to its
/// parent.
pub struct Placed<N, O>(N, Option<Place<O>>);

/// ψ′: the children of a node above the cut get places of their own.
pub struct Places<'a, G, C>(&'a G, C);

impl<N, O, G: Coalgebra<N>, C: Fn(&N) -> bool> Coalgebra<Placed<N, O>> for Places<'_, G, C> {
    fn visit(&self, Placed(node, place): &Placed<N, O>, f: &mut dyn FnMut(Placed<N, O>)) {
        let Places(graph, above) = self;
        let place = place.as_ref().filter(|_| above(node));
        graph.visit(node, &mut |child| match place {
            None => f(Placed(child, None)),
            Some(place) => {
                let (sender, within) = channel();
                // Without a reader, nobody needs the child.
                if place.send(Piece::Within(within)).is_ok() {
                    f(Placed(child, Some(sender)))
                }
            }
        })
    }
}
// ANCHOR_END: places

// ANCHOR: written
/// What a node has written: sent to its place, or kept for its parent.
pub enum Written<O> {
    Sent(Place<O>),
    Kept(Vec<O>),
}

impl<O> Written<O> {
    fn append(&mut self, mut items: Vec<O>) {
        match self {
            Written::Kept(kept) => kept.append(&mut items),
            Written::Sent(_) if items.is_empty() => {}
            // A reader may leave early.
            Written::Sent(place) => _ = place.send(Piece::Written(items)),
        }
    }
}

/// φ′: φ, and what it writes.
pub struct Writes<'a, W>(&'a W);

impl<N, W: Writing<N>> Algebra<Placed<N, W::Item>> for Writes<'_, W> {
    type Heap = (Written<W::Item>, W::Heap);
    type Out = (Vec<W::Item>, W::Out);

    fn init(&self, Placed(node, place): &Placed<N, W::Item>) -> Self::Heap {
        let mut written = place.clone().map_or(Written::Kept(vec![]), Written::Sent);
        let heap = self.0.open(node, &mut |item| written.append(vec![item]));
        (written, heap)
    }

    fn accumulate(&self, (written, heap): &mut Self::Heap, (items, result): Self::Out) {
        written.append(items);
        self.0.accumulate(heap, result)
    }

    fn finalize(&self, (mut written, heap): Self::Heap) -> Self::Out {
        let result = self.0.close(heap, &mut |item| written.append(vec![item]));
        match written {
            Written::Sent(_) => (vec![], result),
            Written::Kept(items) => (items, result),
        }
    }
}
// ANCHOR_END: written

// ANCHOR: stream
/// Runs on a thread of its own, while `reader` has the output on this one.
/// `above` says which nodes give their children places.
pub fn stream<'a, N, G, W, C, E, T>(
    graph: &'a G,
    writing: &'a W,
    exec: &E,
    above: C,
    root: N,
    reader: impl FnOnce(&mut dyn Iterator<Item = W::Item>) -> T,
) -> (W::Out, T)
where
    N: Send,
    G: Coalgebra<N> + Sync,
    W: Writing<N, Item: Send, Out: Send> + Sync,
    C: Fn(&N) -> bool + Send,
    E: Executor<Placed<N, W::Item>, Places<'a, G, C>, Writes<'a, W>> + Sync,
{
    let placed = hylo(Places(graph, above), Writes(writing));
    let (place, output) = channel();
    thread::scope(|s| {
        let run = s.spawn(move || placed.run(exec, Placed(root, Some(place))).1);
        let read = reader(&mut read(output));
        (run.join().unwrap_or_else(|panic| resume_unwind(panic)), read)
    })
}
// ANCHOR_END: stream

// ── A folder as a zip file ──────────────────────────────────

use flate2::{Compression, Crc, write::DeflateEncoder};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// ANCHOR: entry
pub enum Entry {
    File(PathBuf),
    Folder(PathBuf, Vec<PathBuf>),
    Unreadable(io::Error),
}

impl Entry {
    fn at(path: PathBuf) -> Self {
        let read = || match path.is_dir() {
            true => {
                let entries = fs::read_dir(&path)?.map(|e| Ok(e?.path()));
                let mut entries = entries.collect::<io::Result<Vec<_>>>()?;
                entries.sort();
                Ok(Entry::Folder(path.clone(), entries))
            }
            false => Ok(Entry::File(path.clone())),
        };
        read().unwrap_or_else(Entry::Unreadable)
    }

    /// seeds : N → [S]
    fn paths(&self) -> Vec<PathBuf> {
        match self {
            Entry::Folder(_, paths) => paths.clone(),
            _ => vec![],
        }
    }
}
// ANCHOR_END: entry

// ANCHOR: packed
/// Part of a zip file that is written already: its length, and where in it
/// each file begins.
#[derive(Default)]
pub struct Packed {
    length: u64,
    files: Vec<(FileInfo, u64)>,
}

impl Packed {
    /// The two in a row. What is in the second moves back by the first.
    fn append(&mut self, next: Packed) {
        let moved = next.files.into_iter().map(|(file, at)| (file, self.length + at));
        self.files.extend(moved);
        self.length += next.length;
    }
}
// ANCHOR_END: packed

pub struct FileInfo {
    name: String,
    crc: u32,
    packed: u32,
    size: u32,
}

impl FileInfo {
    /// What the header of the file and its line in the index share.
    fn fields(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        for field in [20, 1 << 11, 8, 0, 0x21] {
            out.extend(u16::to_le_bytes(field)); // version, UTF-8, deflate, 1980-01-01
        }
        for field in [self.crc, self.packed, self.size] {
            out.extend(field.to_le_bytes());
        }
        out.extend(small::<u16>(self.name.len())?.to_le_bytes());
        out.extend([0; 2]);
        Ok(out)
    }
}

/// Zip has 16 and 32 bits for its numbers.
fn small<T: TryFrom<usize>>(number: usize) -> io::Result<T> {
    T::try_from(number).map_err(|_| io::Error::other("too large for a zip file without zip64"))
}

/// A file as it stands in the archive: header and content.
fn pack(path: &Path, base: &Path) -> io::Result<(Vec<u8>, FileInfo)> {
    let content = fs::read(path)?;
    let mut crc = Crc::new();
    crc.update(&content);
    let mut deflated = DeflateEncoder::new(Vec::new(), Compression::default());
    deflated.write_all(&content)?;
    let deflated = deflated.finish()?;
    let info = FileInfo {
        name: path.strip_prefix(base).unwrap_or(path).to_string_lossy().into(),
        crc: crc.sum(),
        packed: small(deflated.len())?,
        size: small(content.len())?,
    };
    let bytes = [b"PK\x03\x04", &info.fields()?[..], info.name.as_bytes(), &deflated].concat();
    Ok((bytes, info))
}

/// The index at the end of the archive.
fn index(packed: Packed) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let count = small::<u16>(packed.files.len())?.to_le_bytes();
    for (file, at) in packed.files {
        out.extend(b"PK\x01\x02\x14\x00");
        out.extend(file.fields()?);
        out.extend([0; 10]);
        out.extend(small::<u32>(at as usize)?.to_le_bytes());
        out.extend(file.name.as_bytes());
    }
    let length = small::<u32>(out.len())?.to_le_bytes();
    let start = small::<u32>(packed.length as usize)?.to_le_bytes();
    out.extend([&b"PK\x05\x06\0\0\0\0"[..], &count, &count, &length, &start, &[0; 2]].concat());
    Ok(out)
}

// ANCHOR: zip
/// Writes each file, and comes to where in the archive it is.
struct Archive<'a> {
    base: &'a Path,
}

impl Writing<Entry> for Archive<'_> {
    type Item = Vec<u8>;
    type Heap = io::Result<Packed>;
    type Out = io::Result<Packed>;

    fn open(&self, entry: &Entry, write: &mut dyn FnMut(Vec<u8>)) -> io::Result<Packed> {
        match entry {
            Entry::Folder(..) => Ok(Packed::default()),
            Entry::Unreadable(e) => Err(io::Error::new(e.kind(), e.to_string())),
            Entry::File(path) => {
                let (bytes, info) = pack(path, self.base)?;
                let length = bytes.len() as u64;
                write(bytes);
                Ok(Packed {
                    length,
                    files: vec![(info, 0)],
                })
            }
        }
    }

    fn accumulate(&self, heap: &mut io::Result<Packed>, next: io::Result<Packed>) {
        match (&mut *heap, next) {
            (Ok(packed), Ok(next)) => packed.append(next),
            (Ok(_), Err(e)) => *heap = Err(e),
            (Err(_), _) => {}
        }
    }

    fn close(&self, heap: io::Result<Packed>, _: &mut dyn FnMut(Vec<u8>)) -> io::Result<Packed> {
        heap
    }
}

/// Packs `folder` into `out` while it is still reading.
pub fn zip(folder: &Path, threads: usize, out: &mut impl Write) -> io::Result<()> {
    let entries = grown(Entry::paths, Entry::at);
    let archive = Archive { base: folder };
    let exec = funnel::Spec::for_shared_default(threads);

    let (packed, sent) = stream(
        &entries,
        &archive,
        &exec,
        |_| true,
        Entry::at(folder.into()),
        |files| {
            for bytes in files {
                out.write_all(&bytes)?;
            }
            Ok(())
        },
    );
    sent.and(packed).and_then(|packed| out.write_all(&index(packed)?))
}
// ANCHOR_END: zip

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    /// `<n>` before the children, and `</m>` after them for m nodes.
    struct Tags;

    impl Writing<u32> for Tags {
        type Item = String;
        type Heap = u32;
        type Out = u32;
        fn open(&self, n: &u32, write: &mut dyn FnMut(String)) -> u32 {
            write(format!("<{n}>"));
            1
        }
        fn accumulate(&self, nodes: &mut u32, more: u32) {
            *nodes += more
        }
        fn close(&self, nodes: u32, write: &mut dyn FnMut(String)) -> u32 {
            write(format!("</{nodes}>"));
            nodes
        }
    }

    fn below(n: &u32) -> std::ops::Range<u32> {
        0..*n
    }

    // ANCHOR: law
    #[test]
    fn the_cut_can_be_anywhere() {
        let tree = treeish(below);
        let all = |items: &mut dyn Iterator<Item = String>| items.collect::<String>();
        let expected = stream(&tree, &Tags, &Fused, |_| false, 6, all);
        assert!(expected.1.starts_with("<6><0></1><1><0></1></2><2>"));

        for least in 0..8 {
            assert_eq!(stream(&tree, &Tags, &Fused, |n| *n >= least, 6, all), expected);
            for workers in [0, 1, 3] {
                let exec = funnel::Spec::default(workers);
                assert_eq!(stream(&tree, &Tags, &exec, |n| *n >= least, 6, all), expected);
            }
        }
    }
    // ANCHOR_END: law

    /// Writes its letter. `c` waits until `a` was read.
    struct Letters(std::sync::Mutex<mpsc::Receiver<()>>);

    impl Writing<char> for Letters {
        type Item = char;
        type Heap = ();
        type Out = ();
        fn open(&self, c: &char, write: &mut dyn FnMut(char)) {
            if *c == 'c' {
                self.0
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(20))
                    .expect("`a` was read");
            }
            write(*c)
        }
        fn accumulate(&self, _: &mut (), _: ()) {}
        fn close(&self, _: (), _: &mut dyn FnMut(char)) {}
    }

    // ANCHOR: early
    #[test]
    fn the_reader_has_what_is_done() {
        let word = treeish(|c: &char| if *c == '-' { vec!['a', 'b', 'c'] } else { vec![] });

        // Each letter has a place.
        let (seen, wait) = mpsc::channel();
        let reader = |items: &mut dyn Iterator<Item = char>| -> String {
            items
                .inspect(|c| {
                    if *c == 'a' {
                        seen.send(()).unwrap()
                    }
                })
                .collect()
        };
        let letters = Letters(wait.into());
        let (_, read) = stream(&word, &letters, &funnel::Spec::default(2), |_| true, '-', reader);
        assert_eq!(read, "-abc");

        // The root passes them on, as they arrive.
        let exec = funnel::Spec::for_perworker_arrival(2);
        let (_, read) = stream(&word, &letters, &exec, |_| false, '-', reader);
        assert_eq!(read, "-abc");
    }
    // ANCHOR_END: early

    #[test]
    fn a_reader_may_leave() {
        let tree = treeish(below);
        let (_, first) = stream(
            &tree,
            &Tags,
            &funnel::Spec::default(2),
            |_| true,
            12,
            |items| items.next(),
        );
        assert_eq!(first.unwrap(), "<12>");
    }

    #[test]
    fn a_folder() {
        let folder = std::env::temp_dir().join(format!("hylic-docs-zip-{}", std::process::id()));
        for (name, content) in [
            ("a.txt", "a".repeat(5000)),
            ("b/c.txt", "c".into()),
            ("b/d/e", String::new()),
        ] {
            let path = folder.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let zipped = |threads| {
            let mut out = Vec::new();
            zip(&folder, threads, &mut out).map(|()| out)
        };
        let archive = zipped(0).unwrap();
        assert_eq!(zipped(3).unwrap(), archive);
        let headers = archive.windows(4).filter(|w| w == b"PK\x03\x04").count();
        assert_eq!(headers, 3);

        fs::remove_dir_all(&folder).unwrap();
        assert!(zipped(3).is_err());
    }
}
