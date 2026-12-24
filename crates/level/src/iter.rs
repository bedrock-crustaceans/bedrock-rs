use std::marker::PhantomData;

use leveldb_tokio::{
    Cursor, Error, Pending,
    leveldb::{
        cursor::{IterReply, Move, Pager, Plan},
        engine::IterStep,
    },
};

use crate::{
    db::{Buffer, Database, block_on},
    error::Result,
};

/// Each page is a round trip to the database thread, so a scan of a whole world wants large ones.
const PAGE_ENTRIES: usize = 4096;
const PAGE_BYTES: usize = 256 * 1024;
const NEXT_PAGE: IterStep = IterStep::Next {
    max_entries: PAGE_ENTRIES,
    max_bytes: PAGE_BYTES,
};

/// A key-value tuple returned by the [`Keys`] iterator.
pub struct KvRef<'k, 'db> {
    key: Vec<u8>,
    value: Vec<u8>,
    /// Binds this ref to the parent [`Keys`] iterator.
    _marker: PhantomData<&'k Keys<'db>>,
}

impl KvRef<'_, '_> {
    /// Returns the key of this tuple.
    pub fn key(&self) -> Buffer<'static> {
        Buffer::new(self.key.clone())
    }

    /// Returns the value in this tuple.
    pub fn value(&self) -> Buffer<'static> {
        Buffer::new(self.value.clone())
    }
}

/// An iterator over keys in a `LevelDB` database.
///
/// Besides [`Iterator`], which returns owned copies, records can be read in place with
/// [`next_ref`](Keys::next_ref), and [`seek`](Keys::seek) skips ahead to a key, e.g. to the
/// first record of a chunk.
pub struct Keys<'db> {
    cursor: Cursor,
    pager: Pager,
    /// Whether to ask for the next page while the current one is being read.
    reads_ahead: bool,
    ahead: Option<Pending<IterReply>>,
    error: Option<Error>,
    /// Set by [`seek`](Keys::seek): the iterator already stands on the record the next call returns.
    sought: bool,
    /// Binds this struct to the `db` lifetime to ensure it does not outlive the database.
    _marker: PhantomData<&'db ()>,
}

impl<'db> Keys<'db> {
    /// Creates an iterator over the keys of `db`.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot create an iterator.
    pub fn new(db: &'db Database) -> Result<Self> {
        Self::with_pager(db, Pager::with_page(PAGE_ENTRIES, PAGE_BYTES), true)
    }

    /// Creates an iterator with small pages, for reading a few records after a
    /// [`seek`](Keys::seek).
    pub(crate) fn short(db: &'db Database) -> Result<Self> {
        Self::with_pager(db, Pager::new(), false)
    }

    fn with_pager(db: &'db Database, pager: Pager, reads_ahead: bool) -> Result<Self> {
        Ok(Self {
            cursor: db.cursor()?,
            pager,
            reads_ahead,
            ahead: None,
            error: None,
            sought: false,
            _marker: PhantomData,
        })
    }

    /// Moves to the first record whose key is at or after `key`: the next call to
    /// [`next`](Iterator::next) or [`next_ref`](Keys::next_ref) returns it.
    pub fn seek(&mut self, key: &[u8]) {
        self.go(Move::Seek(key.to_vec()));
        self.sought = true;
    }

    /// Moves to the next record like [`next`](Iterator::next), but returns its key and value
    /// without copying them. They are valid until the iterator moves again.
    pub fn next_ref(&mut self) -> Option<(&[u8], &[u8])> {
        if !self.step() {
            return None;
        }
        self.pager.current()
    }

    /// The record the iterator stands on: the one the last call to [`next_ref`](Keys::next_ref)
    /// or [`next`](Iterator::next) returned, or after [`seek`](Keys::seek) the one the next call
    /// returns. `None` past the last record.
    pub fn current(&self) -> Option<(&[u8], &[u8])> {
        self.pager.current()
    }

    /// The error that ended the iteration early, if any. The iterator stops at a record it cannot
    /// read as if it had reached the last one; this tells the two apart.
    ///
    /// # Errors
    ///
    /// Returns the read error that stopped the iterator.
    pub fn status(&self) -> Result<()> {
        match &self.error {
            Some(err) => Err(err.clone().into()),
            None => Ok(()),
        }
    }

    /// Moves to the record the next call returns; `false` past the last one.
    fn step(&mut self) -> bool {
        if std::mem::take(&mut self.sought) {
            self.pager.current().is_some()
        } else {
            self.go(Move::Next)
        }
    }

    fn go(&mut self, movement: Move) -> bool {
        if self.error.is_some() {
            return false;
        }
        let mut plan = self.pager.start(movement);
        loop {
            let step = match plan {
                Plan::Ready(found) => return found,
                Plan::Send(step) => step,
            };
            let pending = match (self.ahead.take(), step) {
                (Some(ahead), IterStep::Next { .. }) => ahead,
                (_, step) => self.cursor.step(step),
            };
            let reply = block_on(pending);
            if self.reads_ahead && matches!(&reply, Ok(IterReply::Page(page)) if !page.exhausted) {
                self.ahead = Some(self.cursor.step(NEXT_PAGE));
            }
            plan = match self.pager.accept(reply) {
                Ok(plan) => plan,
                Err(err) => {
                    self.error = Some(err);
                    return false;
                }
            };
        }
    }
}

impl<'k, 'db> Iterator for &'k mut Keys<'db> {
    type Item = KvRef<'k, 'db>;

    fn next(&mut self) -> Option<KvRef<'k, 'db>> {
        if !self.step() {
            return None;
        }

        let (key, value) = self.pager.current()?;
        Some(KvRef {
            key: key.to_vec(),
            value: value.to_vec(),
            _marker: PhantomData,
        })
    }
}
