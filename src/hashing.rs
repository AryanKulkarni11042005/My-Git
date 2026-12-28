use sha1::{Digest, Sha1};

pub fn hash_object(kind: &str, contents: &[u8]) -> String {
    let header = format!("{kind} {}\0", contents.len());
    let mut store = Vec::with_capacity(header.len() + contents.len());
    store.extend_from_slice(header.as_bytes());
    store.extend_from_slice(contents);
    let hash_bytes = Sha1::digest(&store);
    let hex_string = hex::encode(hash_bytes);
    hex_string
}
