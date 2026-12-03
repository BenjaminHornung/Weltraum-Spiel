use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

use serde::{Serialize, Serializer};

#[derive(Clone, Copy)]
pub(crate) struct Checksum(u64);

impl Default for Checksum {
    fn default() -> Self {
        Self(0xcbf29ce484222325)
    }
}

impl Checksum {
    pub(crate) fn raw(self) -> u64 {
        self.0
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }

    pub fn value(&mut self, value: &impl Serialize) {
        serde_json::to_writer(&mut *self, value).expect("write state to checksum");
        self.bytes(b"\n");
    }

    pub fn finish(self) -> String {
        format!("{:016x}", self.0)
    }
}

impl Write for Checksum {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn sorted_set<K: Serialize + Ord, S: Serializer>(
    set: &HashSet<K>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut keys: Vec<_> = set.iter().collect();
    keys.sort_unstable();
    keys.serialize(serializer)
}

pub(crate) fn sorted_map<K: Serialize + Ord, V: Serialize, S: Serializer>(
    map: &HashMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by_key(|(key, _)| *key);
    entries.serialize(serializer)
}
