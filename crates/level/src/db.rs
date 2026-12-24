use std::{
    hint::spin_loop,
    marker::PhantomData,
    ops::Deref,
    path::Path,
    pin::pin,
    task::{Context, Poll, Waker},
};

use leveldb_tokio::{
    Cursor, Db, Options, WriteOptions,
    compressor::{RawDeflateCompressor, ZlibCompressor},
};
use tokio::runtime::{Builder, Runtime};

use crate::{error::Result, iter::Keys};

/// Tables are written with a 32 KiB block size. Every read decompresses a whole block, so
/// larger blocks make point lookups of single chunk records much slower.
const BLOCK_SIZE: usize = 32 * 1024;

/// How a [`Database`] is opened.
#[derive(Debug, Clone, Copy)]
pub struct OpenOptions {
    /// Deflate level from 0 (store) to 10 (slowest). Level 1 writes about three times faster than
    /// level 6 for roughly 7% more disk space.
    pub compression_level: u8,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            compression_level: 1,
        }
    }
}

/// How often to poll for an answer before putting the thread to sleep. Most answers take a few
/// microseconds, less than it takes to sleep and wake up again.
const SPINS: usize = 1000;

pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..SPINS {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        spin_loop();
    }
    pollster::block_on(future)
}

/// Blocks are read and decoded on the database's own thread. The caller waits for them either way,
/// and handing each block to other threads costs more than it saves.
///
/// The game writes raw deflate blocks and reads zlib ones too. Snappy and uncompressed blocks,
/// which other tools write, are always readable.
fn options(open: OpenOptions) -> Options {
    let level = open.compression_level.min(10);
    Options::default()
        .create_if_missing(true)
        .block_size(BLOCK_SIZE)
        .inline_reads(true)
        .inline_decode_limit(usize::MAX)
        .register_compressor(ZlibCompressor::new(level))
        .compressor(RawDeflateCompressor::new(level))
}

/// An owned copy of a value read out of the database.
#[derive(Debug)]
pub struct Buffer<'db>(Vec<u8>, PhantomData<&'db ()>);

impl Buffer<'_> {
    pub(crate) fn new(data: Vec<u8>) -> Self {
        Self(data, PhantomData)
    }
}

impl Deref for Buffer<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8]> for Buffer<'_> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl From<Buffer<'_>> for Vec<u8> {
    fn from(buf: Buffer<'_>) -> Self {
        buf.0
    }
}

/// A group of inserts and removals applied together by [`Database::write`]. Writing a chunk's
/// records as one batch is much cheaper than inserting them one at a time.
#[derive(Default)]
pub struct WriteBatch(leveldb_tokio::WriteBatch);

impl WriteBatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues an insertion of `value` at `key`.
    pub fn insert<K: AsRef<[u8]>, V: AsRef<[u8]>>(&mut self, key: K, value: V) {
        self.0.put(key.as_ref(), value.as_ref());
    }

    /// Queues the removal of `key`.
    pub fn remove<K: AsRef<[u8]>>(&mut self, key: K) {
        self.0.delete(key.as_ref());
    }

    /// The amount of queued operations.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A `LevelDB` database, used with blocking calls.
///
/// It runs on a tokio runtime of its own, so it needs none from the caller. A call blocks its
/// thread until the answer is there, which holds up other tasks if that thread runs an async
/// runtime. Compaction runs in the background.
///
/// Dropping it closes the database like [`close`](Self::close), but ignores an error.
pub struct Database {
    db: Db,
    runtime: Option<Runtime>,
}

impl Database {
    /// Opens a `LevelDB` database at the specified `path`. This `path` should point to the `db` directory
    /// of a world, not the world itself.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be opened, for example when another process
    /// holds its lock.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with(path, OpenOptions::default())
    }

    /// Opens a `LevelDB` database like [`open`](Self::open) with the given [`OpenOptions`].
    ///
    /// # Errors
    ///
    /// Returns an error under the same conditions as [`open`](Self::open).
    pub fn open_with(path: impl AsRef<Path>, options: OpenOptions) -> Result<Self> {
        Self::open_raw(path.as_ref(), self::options(options))
    }

    fn open_raw(path: &Path, options: Options) -> Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("bedrock-level")
            .enable_time()
            .build()?;
        let opened = {
            let _context = runtime.enter();
            block_on(Db::open(path, options))
        };
        match opened {
            Ok(db) => Ok(Self {
                db,
                runtime: Some(runtime),
            }),
            Err(err) => {
                runtime.shutdown_background();
                Err(err.into())
            }
        }
    }

    /// Writes everything still in memory to a table and closes the database, releasing its lock.
    ///
    /// # Errors
    ///
    /// Returns an error if the last writes cannot be stored in a table. They are still in the log
    /// and are read back from it when the database is opened again.
    pub fn close(self) -> Result<()> {
        block_on(self.db.close())?;
        Ok(())
    }

    /// Compacts the whole database and returns once that is done. The database compacts by itself
    /// as it is written to, so this is only needed to make a finished world as small as possible.
    ///
    /// # Errors
    ///
    /// Returns an error if the compaction fails.
    pub fn compact(&self) -> Result<()> {
        block_on(self.db.compact_all())?;
        Ok(())
    }

    /// Applies every write in `batch` atomically, as a single write to the log.
    ///
    /// # Errors
    ///
    /// Returns an error if the write to the log fails.
    pub fn write(&self, batch: WriteBatch) -> Result<()> {
        block_on(self.db.write(batch.0))?;
        Ok(())
    }

    /// Applies `batch` like [`write`](Self::write) and waits until the log is flushed to disk, so
    /// the write survives a crash of the machine, not only of the process. Slower; meant for
    /// saves the user asked for.
    ///
    /// # Errors
    ///
    /// Returns an error if the write to the log or the flush fails.
    pub fn write_sync(&self, batch: WriteBatch) -> Result<()> {
        block_on(self.db.write_with(batch.0, WriteOptions::synced()))?;
        Ok(())
    }

    /// Creates a cursor over the entries present now.
    pub(crate) fn cursor(&self) -> Result<Cursor> {
        Ok(block_on(self.db.cursor())?)
    }

    /// Creates an iterator over all the keys in this database.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot create an iterator.
    pub fn keys(&self) -> Result<Keys<'_>> {
        Keys::new(self)
    }

    /// Attempts to retrieve the given key from the database.
    ///
    /// # Errors
    ///
    /// Returns an error if reading from the database fails. A missing key is `Ok(None)`.
    pub fn get<K>(&self, key: K) -> Result<Option<Buffer<'_>>>
    where
        K: AsRef<[u8]>,
    {
        Ok(block_on(self.db.get(key))?.map(Buffer::new))
    }

    /// Retrieves many keys at once, in the order given. Faster than calling [`get`](Self::get)
    /// for each.
    ///
    /// # Errors
    ///
    /// Returns an error if reading any of them fails. A missing key is `None`.
    pub fn get_many<K>(&self, keys: impl IntoIterator<Item = K>) -> Result<Vec<Option<Buffer<'_>>>>
    where
        K: AsRef<[u8]>,
    {
        let values = block_on(self.db.get_many(keys))?;
        Ok(values
            .into_iter()
            .map(|value| value.map(Buffer::new))
            .collect())
    }

    /// Inserts a key-value pair into the database.
    ///
    /// # Errors
    ///
    /// Returns an error if the write fails.
    pub fn insert<K, V>(&self, key: K, value: V) -> Result<()>
    where
        K: AsRef<[u8]>,
        V: AsRef<[u8]>,
    {
        block_on(self.db.put(key, value))?;
        Ok(())
    }

    /// Removes a key from the database.
    ///
    /// # Errors
    ///
    /// Returns an error if the write fails.
    pub fn remove<K>(&self, key: K) -> Result<()>
    where
        K: AsRef<[u8]>,
    {
        block_on(self.db.delete(key))?;
        Ok(())
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        let _ = block_on(self.db.close());
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use leveldb_tokio::compressor::SnappyCompressor;

    /// A value that shrinks well past the builder's keep-compressed threshold, so its block is
    /// stamped with the write compressor's id rather than falling back to id 0.
    fn compressible_value(seed: u8) -> Vec<u8> {
        let mut v = Vec::with_capacity(64 * 1024);
        for i in 0..(64 * 1024) {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "i is non-negative and only its low nibble is kept"
            )]
            v.push(seed ^ (i as u8 & 0x0f));
        }
        v
    }

    /// A value with no exploitable redundancy, so its block cannot beat the threshold and is
    /// stored under id 0.
    fn incompressible_value(seed: u64) -> Vec<u8> {
        let mut state = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut v = Vec::with_capacity(64 * 1024);
        for _ in 0..(64 * 1024) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[expect(
                clippy::cast_possible_truncation,
                reason = "each step contributes the low byte of the xorshift state"
            )]
            v.push(state as u8);
        }
        v
    }

    /// Writes `entries` into a fresh table; closing the database flushes them, so the block
    /// compressor actually runs.
    fn write_table(path: &Path, options: Options, entries: &[(Vec<u8>, Vec<u8>)]) {
        let db = Database::open_raw(path, options).unwrap();
        for (key, value) in entries {
            db.insert(key, value).unwrap();
        }
        db.close().unwrap();
    }

    /// Reads every entry back through the standard Bedrock options and asserts byte-identity.
    fn assert_reads_back(path: &Path, entries: &[(Vec<u8>, Vec<u8>)]) {
        let db = Database::open(path).unwrap();
        for (key, value) in entries {
            let got = db.get(key).unwrap().expect("value present");
            assert_eq!(&*got, value.as_slice());
        }
    }

    fn compressible_entries() -> Vec<(Vec<u8>, Vec<u8>)> {
        (0u8..80)
            .map(|i| (format!("key{i:03}").into_bytes(), compressible_value(i)))
            .collect()
    }

    fn roundtrip_with(options: Options) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db");
        let entries = compressible_entries();
        write_table(&path, options, &entries);
        assert_reads_back(&path, &entries);
    }

    #[test]
    fn reads_back_raw_deflate_tables() {
        roundtrip_with(options(OpenOptions::default()));
    }

    #[test]
    fn reads_back_zlib_tables() {
        roundtrip_with(options(OpenOptions::default()).compressor(ZlibCompressor::new(1)));
    }

    #[test]
    fn reads_back_snappy_tables() {
        roundtrip_with(options(OpenOptions::default()).compressor(SnappyCompressor));
    }

    #[test]
    fn reads_back_uncompressed_tables() {
        roundtrip_with(options(OpenOptions::default()).no_compression());
    }

    #[test]
    fn reads_back_incompressible_values_stored_uncompressed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db");
        let entries: Vec<_> = (0u64..64)
            .map(|i| (format!("key{i:03}").into_bytes(), incompressible_value(i)))
            .collect();
        write_table(&path, options(OpenOptions::default()), &entries);
        assert_reads_back(&path, &entries);
    }

    #[test]
    fn corrupt_block_surfaces_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db");
        // A handful of small entries produce a single table with one data block, so the corruption
        // below lands in that block while the trailing index and footer stay intact and the read
        // still resolves the block handle.
        let entries: Vec<_> = (0u8..8)
            .map(|i| (vec![b'k', i], compressible_value(i)))
            .collect();
        write_table(&path, options(OpenOptions::default()), &entries);

        let table = std::fs::read_dir(&path)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.extension().is_some_and(|ext| ext == "ldb"))
            .expect("flushed table");
        // Flip bytes just inside the first data block; the stored block checksum no longer matches,
        // so a read of a key in that block must fail rather than return a bad value or panic.
        let mut bytes = std::fs::read(&table).unwrap();
        for byte in bytes.iter_mut().skip(4).take(16) {
            *byte ^= 0xff;
        }
        std::fs::write(&table, &bytes).unwrap();

        let db = Database::open(&path).unwrap();
        assert!(matches!(db.get(&entries[0].0), Err(Error::LevelDbError(_))));
    }
}
