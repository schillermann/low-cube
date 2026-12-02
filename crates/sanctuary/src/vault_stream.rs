use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Read, Write};
use std::path::Path;
use std::sync::Mutex;
use world::{ByteCodec as _, Lz4Codec, WorldFact};

const WAL_MAGIC: &[u8; 8] = b"LCWAL03\n";

/// Polymorphic buffered WAL handle avoiding nullable `Option<BufWriter<File>>` state and rejecting legacy pre-rebuild streams.
pub enum VaultStream {
    Dormant,
    Open(Mutex<BufWriter<File>>),
}

impl VaultStream {
    pub(crate) fn open_append(path: &Path) -> std::io::Result<Self> {
        let fresh = std::fs::metadata(path).map_or(true, |m| m.len() == 0);
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let mut writer = BufWriter::with_capacity(16_384, file);
        if fresh {
            writer.write_all(WAL_MAGIC)?;
            writer.flush()?;
        }
        Ok(Self::Open(Mutex::new(writer)))
    }

    pub(crate) fn write_frame(&mut self, path: &Path, payload: &[u8]) {
        if matches!(self, Self::Dormant) {
            if let Ok(opened) = Self::open_append(path) {
                *self = opened;
            }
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

    pub(crate) fn read_raw_frames(path: &Path) -> std::io::Result<Option<Vec<Vec<u8>>>> {
        let Ok(mut file) = File::open(path) else {
            return Ok(None);
        };
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        if !buf.starts_with(WAL_MAGIC) {
            return Ok(None);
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
        Ok(Some(out))
    }

    pub(crate) fn read_decoded_frames(path: &Path) -> std::io::Result<Option<Vec<WorldFact>>> {
        let Some(frames) = Self::read_raw_frames(path)? else {
            return Ok(None);
        };
        let mut out = Vec::with_capacity(frames.len());
        for raw in frames {
            if let Some((fact, _)) = WorldFact::decode(&raw) {
                out.push(fact);
            }
        }
        Ok(Some(out))
    }

    pub(crate) fn rewrite_atomic(journal_path: &Path, facts: &[WorldFact]) -> std::io::Result<()> {
        let tmp_path = std::path::PathBuf::from(format!("{}.tmp", journal_path.display()));
        {
            let file = OpenOptions::new().create(true).write(true).truncate(true).open(&tmp_path)?;
            let mut writer = BufWriter::with_capacity(16_384, file);
            writer.write_all(WAL_MAGIC)?;
            let mut payload = Vec::with_capacity(128);
            let mut packed = Vec::with_capacity(128);
            let codec = Lz4Codec::new();
            for fact in facts {
                payload.clear();
                packed.clear();
                fact.inscribe(&mut payload);
                codec.compress(&payload, &mut packed);
                writer.write_all(&(packed.len() as u32).to_le_bytes())?;
                writer.write_all(&packed)?;
            }
            writer.flush()?;
        }
        std::fs::rename(&tmp_path, journal_path)
    }
}
