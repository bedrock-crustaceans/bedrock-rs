//! A pack opened the way a host opens a folder: its files listed and indexed, none of them
//! read beyond the manifest.

use std::collections::{BTreeMap, VecDeque};

use bedrock_addon::load::{
    Answerer, DirEntry, EntryKind, Input, KeyRequest, PackLoader, ReadRange, Request, RootId, Work,
    drive,
};
use bedrock_addon::pack::{OpenOptions, Pack};
use bedrock_addon::storage::ContentKey;
use bytes::Bytes;

/// A folder in memory: every read answered from `files`, every job run inline, in the order
/// the loader asked.
struct Folder {
    files: BTreeMap<String, Bytes>,
    answers: VecDeque<Input>,
}

impl Answerer for Folder {
    fn dispatch(&mut self, work: Work) {
        let input = match work {
            Work::Job(job) => Input::JobDone(job.run()),
            Work::Read(Request::ListDir { location, .. }) => Input::Dir {
                location,
                entries: self
                    .files
                    .iter()
                    .map(|(name, bytes)| DirEntry {
                        name: name.as_str().into(),
                        lossy: false,
                        kind: EntryKind::File {
                            len: bytes.len() as u64,
                        },
                    })
                    .collect(),
            },
            Work::Read(Request::ReadFile {
                location, range, ..
            }) => match self.files.get(location.path.as_str()) {
                Some(bytes) => Input::File {
                    location,
                    bytes: match range {
                        ReadRange::Prefix(n) => bytes.slice(..(n as usize).min(bytes.len())),
                        ReadRange::Whole => bytes.clone(),
                    },
                },
                None => Input::Missing { location },
            },
        };
        self.answers.push_back(input);
    }

    fn next(&mut self) -> Option<Input> {
        self.answers.pop_front()
    }

    fn key(&mut self, _: &KeyRequest) -> Option<ContentKey> {
        None
    }
}

/// A format-2 manifest with UUID `n` and one module of `module` type.
fn manifest(n: u128, module: &str) -> String {
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "pack {n}", "description": "", "uuid": "{}",
              "version": [1, 0, 0], "min_engine_version": [1, 21, 0] }},
  "modules": [{{ "type": "{module}", "uuid": "{}", "version": [1, 0, 0] }}]
}}"#,
        uuid::Uuid::from_u128(n),
        uuid::Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
    )
}

/// The pack `n` with one module of `module` (`"data"`, `"resources"`) and `files`, opened from
/// a folder.
pub fn opened_folder(n: u128, module: &str, files: &[(&'static str, &[u8])]) -> Pack {
    let mut all = BTreeMap::from([("manifest.json".to_owned(), Bytes::from(manifest(n, module)))]);
    for (path, bytes) in files {
        all.insert((*path).to_owned(), Bytes::copy_from_slice(bytes));
    }
    let mut folder = Folder {
        files: all,
        answers: VecDeque::new(),
    };
    let mut loader = PackLoader::directory(RootId(1), OpenOptions::default());
    drive(&mut loader, &mut folder)
        .expect("the loader runs to its end")
        .expect("the folder opens")
}
