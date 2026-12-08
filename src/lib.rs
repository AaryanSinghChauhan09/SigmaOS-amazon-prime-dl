#![forbid(unsafe_code)]
//! SigmaOS-amazon-prime-dl: Amazon Prime video downloader model.
//!
//! Real implementation: videos, downloads, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub id: String,
    pub video_id: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmazonPrimeDlError {
    EmptyVideoName,
    DuplicateVideo(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AmazonPrimeDlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyVideoName => write!(f, "video name must not be empty"),
            Self::DuplicateVideo(id) => write!(f, "duplicate video {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AmazonPrimeDlError {}

pub struct AmazonPrimeDl {
    pub name: String,
    videos: BTreeMap<String, Video>,
    downloads: BTreeMap<String, Download>,
}

impl AmazonPrimeDl {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            videos: BTreeMap::new(),
            downloads: BTreeMap::new(),
        }
    }

    pub fn add_video(&mut self, v: Video) -> Result<(), AmazonPrimeDlError> {
        if v.name.trim().is_empty() {
            return Err(AmazonPrimeDlError::EmptyVideoName);
        }
        let id = v.id.clone();
        if self.videos.contains_key(&id) {
            return Err(AmazonPrimeDlError::DuplicateVideo(id.clone()));
        }
        self.videos.insert(id, v);
        Ok(())
    }

    pub fn video_count(&self) -> usize {
        self.videos.len()
    }

    pub fn get_video(&self, id: &str) -> Option<&Video> {
        self.videos.get(id)
    }

    pub fn add_download(&mut self, d: Download) {
        self.downloads.insert(d.id.clone(), d);
    }

    pub fn get_download(&self, id: &str) -> Option<&Download> {
        self.downloads.get(id)
    }
    /// Iterate all video entries in id-sorted order.
    pub fn video_items(&self) -> impl Iterator<Item = &Video> {
        self.videos.values()
    }
    /// Iterate all download entries in id-sorted order.
    pub fn download_items(&self) -> impl Iterator<Item = &Download> {
        self.downloads.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.videos.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.url)].join("\t")
            ));
        }
        for e in self.downloads.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.video_id), flat(&e.path)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AmazonPrimeDlError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AmazonPrimeDlError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AmazonPrimeDlError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_video(Video {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        url: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_download(Download {
                        id: v[0].to_string(),
                        video_id: v[1].to_string(),
                        path: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AmazonPrimeDl::new("AmazonPrimeDl");
        assert_eq!(a.name, "AmazonPrimeDl");
        assert_eq!(a.video_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AmazonPrimeDl::new("AmazonPrimeDl");
        let video = Video {
            id: "v1".into(),
            name: "Movie".into(),
            url: "https://prime.com/m".into(),
        };
        a.add_video(video).unwrap();
        assert_eq!(a.video_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AmazonPrimeDl::new("AmazonPrimeDl");
        let video = Video {
            id: "x".into(),
            name: "".into(),
            url: "x".into(),
        };
        assert!(a.add_video(video).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AmazonPrimeDl::new("AmazonPrimeDl");
        let video = Video {
            id: "x".into(),
            name: "X".into(),
            url: "x".into(),
        };
        a.add_video(video).unwrap();
        let video2 = Video {
            id: "x".into(),
            name: "X".into(),
            url: "x".into(),
        };
        assert!(a.add_video(video2).is_err());
    }
}
