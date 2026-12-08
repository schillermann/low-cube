use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Error, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use world::{ByteCodec as _, Lz4Codec, WorldFact};

const WAL_MAGIC: &[u8; 8] = b"LCWAL03\n";

/// Polymorphic outcome of inspecting a WAL tape on disk without conflating absence with header mismatch.
#[derive(Debug, PartialEq, Eq)]
pub enum VaultJournal {
    Absent,
    Frames(Vec<Vec<u8>>),
    ForeignHeader,
}

/// Focused contract for reading, rewriting, and opening an append-only WAL tape on disk.
pub trait VaultTape {
    fn read_journal(&self) -> std::io::Result<VaultJournal>;
    fn open_stream(&self) -> std::io::Result<VaultStream>;
    fn rewrite_frames(&self, payloads: &[Vec<u8>]) -> std::io::Result<()>;
}

/// Polymorphic buffered WAL handle avoiding nullable `Option<BufWriter<File>>` state (`1` variant payload).
pub enum VaultStream {
    Dormant,
    Open(Mutex<BufWriter<File>>),
}

impl VaultStream {
    pub(crate) fn write_frame(&mut self, path: &Path, payload: &[u8]) {
        if matches!(self, Self::Dormant) {
            let opened = Lz4VaultTape::new(path.to_path_buf())
                .open_stream()
                .expect("WAL tape must carry a valid LCWAL03 header before appending");
            *self = opened;
        }
        if let Self::Open(lock) = self {
            if let Ok(mut out) = lock.lock() {
                let mut packed = Vec::with_capacity(payload.len() + 8);
                Lz4Codec::new().compress(payload, &mut packed);
                let len_bytes = (packed.len() as u32).to_le_bytes();
                let _ = out.write_all(&len_bytes);
                let _ = out.write_all(&packed);
            }
        }
    }

    pub(crate) fn flush_pending(&mut self) {
        if let Self::Open(lock) = self {
            if let Ok(mut out) = lock.lock() {
                let _ = out.flush();
            }
        }
    }
}

/// Core LZ4-framed `LCWAL03` tape failing fast on any foreign or corrupt header (`1` field).
pub struct Lz4VaultTape {
    path: PathBuf,
}

impl Lz4VaultTape {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn verify_existing_header(&self) -> std::io::Result<bool> {
        let mut file = match File::open(&self.path) {
            Ok(f) => f,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(true),
            Err(err) => return Err(err),
        };
        let mut header = [0u8; 8];
        let read = file.read(&mut header)?;
        if read == 0 {
            return Ok(true);
        }
        if read == WAL_MAGIC.len() && &header == WAL_MAGIC {
            return Ok(false);
        }
        Err(Error::new(
            ErrorKind::InvalidData,
            format!("WAL header mismatch in '{}': expected LCWAL03", self.path.display()),
        ))
    }
}

impl VaultTape for Lz4VaultTape {
    fn read_journal(&self) -> std::io::Result<VaultJournal> {
        let mut file = match File::open(&self.path) {
            Ok(f) => f,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(VaultJournal::Absent),
            Err(err) => return Err(err),
        };
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        if buf.is_empty() {
            return Ok(VaultJournal::Absent);
        }
        if !buf.starts_with(WAL_MAGIC) {
            return Ok(VaultJournal::ForeignHeader);
        }
        let mut cursor = WAL_MAGIC.len();
        let mut out = Vec::new();
        let codec = Lz4Codec::new();
        while cursor + 4 <= buf.len() {
            let frame_len = u32::from_le_bytes([
                buf[cursor],
                buf[cursor + 1],
                buf[cursor + 2],
                buf[cursor + 3],
            ]) as usize;
            cursor += 4;
            if cursor + frame_len > buf.len() {
                break;
            }
            let mut raw = Vec::new();
            if codec.decompress(&buf[cursor..cursor + frame_len], &mut raw).is_some() {
                out.push(raw);
            }
            cursor += frame_len;
        }
        Ok(VaultJournal::Frames(out))
    }

    fn open_stream(&self) -> std::io::Result<VaultStream> {
        let fresh = self.verify_existing_header()?;
        let file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        let mut writer = BufWriter::with_capacity(16_384, file);
        if fresh {
            writer.write_all(WAL_MAGIC)?;
            writer.flush()?;
        }
        Ok(VaultStream::Open(Mutex::new(writer)))
    }

    fn rewrite_frames(&self, payloads: &[Vec<u8>]) -> std::io::Result<()> {
        let tmp_path = PathBuf::from(format!("{}.tmp", self.path.display()));
        {
            let file = OpenOptions::new().create(true).write(true).truncate(true).open(&tmp_path)?;
            let mut writer = BufWriter::with_capacity(16_384, file);
            writer.write_all(WAL_MAGIC)?;
            let mut packed = Vec::with_capacity(128);
            let codec = Lz4Codec::new();
            for payload in payloads {
                packed.clear();
                codec.compress(payload, &mut packed);
                writer.write_all(&(packed.len() as u32).to_le_bytes())?;
                writer.write_all(&packed)?;
            }
            writer.flush()?;
        }
        std::fs::rename(&tmp_path, &self.path)
    }
}

/// `VaultTape` decorator purging obsolete foreign-header WAL files before fresh `LCWAL03` streams open (`2` fields).
pub struct CleanHeaderTape<T> {
    origin: T,
    path: PathBuf,
}

impl<T> CleanHeaderTape<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T, path: PathBuf) -> Self {
        Self { origin, path }
    }
}

impl<T: VaultTape> VaultTape for CleanHeaderTape<T> {
    fn read_journal(&self) -> std::io::Result<VaultJournal> {
        match self.origin.read_journal()? {
            VaultJournal::ForeignHeader => {
                std::fs::remove_file(&self.path)?;
                Ok(VaultJournal::Absent)
            }
            outcome => Ok(outcome),
        }
    }

    fn open_stream(&self) -> std::io::Result<VaultStream> {
        self.origin.open_stream()
    }

    fn rewrite_frames(&self, payloads: &[Vec<u8>]) -> std::io::Result<()> {
        self.origin.rewrite_frames(payloads)
    }
}

/// `VaultTape` decorator encoding and decoding typed `WorldFact` records over raw byte frames (`1` field).
pub struct FactTape<T> {
    origin: T,
}

impl<T> FactTape<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: VaultTape> FactTape<T> {
    pub fn read_facts(&self) -> std::io::Result<Vec<WorldFact>> {
        match self.origin.read_journal()? {
            VaultJournal::Frames(frames) => {
                let mut out = Vec::with_capacity(frames.len());
                for raw in frames {
                    if let Some((fact, _)) = WorldFact::decode(&raw) {
                        out.push(fact);
                    }
                }
                Ok(out)
            }
            VaultJournal::Absent => Ok(Vec::new()),
            VaultJournal::ForeignHeader => Err(Error::new(
                ErrorKind::InvalidData,
                "WAL tape carries a foreign header; wrap with CleanHeaderTape to reset",
            )),
        }
    }

    pub fn rewrite_facts(&self, facts: &[WorldFact]) -> std::io::Result<()> {
        let mut payloads = Vec::with_capacity(facts.len());
        for fact in facts {
            let mut raw = Vec::with_capacity(128);
            fact.inscribe(&mut raw);
            payloads.push(raw);
        }
        self.origin.rewrite_frames(&payloads)
    }

    pub fn open_stream(&self) -> std::io::Result<VaultStream> {
        self.origin.open_stream()
    }
}
