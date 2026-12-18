use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tempfile::NamedTempFile;

use crate::{seed, settings::Settings};

pub struct Store {
    root: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct Metadata {
    pub title: String,
    pub date: String,
    pub topic: String,
    pub author: String,
    #[serde(default)]
    pub excerpt: String,
    #[serde(default)]
    pub id: i64,
}

pub struct Post {
    pub meta: Metadata,
    pub body: String,
}

// Keep visitor IDs in storage only, never on the types used as page props.
pub type Votes = BTreeMap<String, i64>;

#[derive(Default, Serialize, Deserialize)]
pub struct Threads {
    pub post_votes: Votes,
    pub comments: Vec<StoredComment>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct StoredComment {
    pub id: i64,
    pub author: String,
    pub body: String,
    pub created_at: String,
    pub deleted: bool,
    pub votes: Votes,
    pub replies: Vec<StoredComment>,
}

fn invalid(path: &Path, message: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {message}", path.display()),
    )
}

fn read_json<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    serde_json::from_slice(&fs::read(path)?).map_err(|e| invalid(path, e))
}

// Write next to the destination so renaming never crosses filesystems.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut tmp = NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

fn write_json(path: &Path, data: &impl Serialize) -> io::Result<()> {
    let mut bytes = serde_json::to_vec_pretty(data)?;
    bytes.push(b'\n');
    write(path, &bytes)
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 250
        && slug
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

impl Store {
    pub fn open(root: &Path, with_seed: bool) -> io::Result<Self> {
        let store = Self { root: root.into() };
        let fresh = !root.join("settings.json").try_exists()?;
        fs::create_dir_all(root.join("posts"))?;
        fs::create_dir_all(root.join("comments"))?;
        let mut settings = if fresh {
            Settings::default()
        } else {
            store.settings()?
        };
        let seed = with_seed && !settings.demo_seeded;
        if seed {
            seed::once(&store, &mut settings)?;
        }
        if fresh && store.has_post(seed::FEATURE)? {
            settings.featured_slug = Some(seed::FEATURE.into());
        }
        if fresh || seed {
            store.save_settings(&settings)?;
        }
        Ok(store)
    }

    pub fn settings(&self) -> io::Result<Settings> {
        let path = self.root.join("settings.json");
        let mut settings: Settings = read_json(&path)?;
        if !settings.site.valid_limits() || settings.topics.is_empty() {
            return Err(invalid(&path, "invalid site limits or empty topics"));
        }
        settings.topics.sort_by_key(|s| s.to_ascii_lowercase());
        Ok(settings)
    }

    pub fn save_settings(&self, settings: &Settings) -> io::Result<()> {
        write_json(&self.root.join("settings.json"), settings)
    }

    fn post_path(&self, slug: &str) -> PathBuf {
        self.root.join("posts").join(format!("{slug}.md"))
    }

    fn threads_path(&self, slug: &str) -> PathBuf {
        self.root.join("comments").join(format!("{slug}.json"))
    }

    pub fn has_post(&self, slug: &str) -> io::Result<bool> {
        if !valid_slug(slug) {
            return Ok(false);
        }
        match self.post_path(slug).symlink_metadata() {
            Ok(meta) => Ok(meta.is_file()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub fn available(&self, slug: &str) -> io::Result<bool> {
        Ok(valid_slug(slug)
            && !self.post_path(slug).try_exists()?
            && !self.threads_path(slug).try_exists()?)
    }

    pub fn posts(&self) -> io::Result<Vec<(String, Post)>> {
        let mut posts = Vec::new();
        for entry in fs::read_dir(self.root.join("posts"))? {
            let name = entry?.file_name();
            if let Some(slug) = name.to_str().and_then(|s| s.strip_suffix(".md"))
                && let Some(post) = self.post(slug)?
            {
                posts.push((slug.to_owned(), post));
            }
        }
        Ok(posts)
    }

    pub fn post(&self, slug: &str) -> io::Result<Option<Post>> {
        if !self.has_post(slug)? {
            return Ok(None);
        }
        let path = self.post_path(slug);
        let text = fs::read_to_string(&path)?;
        let mut lines = text.split_inclusive('\n');
        if lines.next().map(str::trim_end) != Some("---") {
            return Err(invalid(&path, "missing YAML front matter"));
        }
        let mut header = String::new();
        for line in lines.by_ref() {
            if line.trim_end() == "---" {
                let meta = serde_saphyr::from_str(&header).map_err(|e| invalid(&path, e))?;
                return Ok(Some(Post {
                    meta,
                    body: lines.collect(),
                }));
            }
            header.push_str(line);
        }
        Err(invalid(&path, "missing end of YAML front matter"))
    }

    pub fn save_post(&self, slug: &str, post: &Post) -> io::Result<()> {
        let yaml = serde_saphyr::to_string(&post.meta).map_err(io::Error::other)?;
        let text = format!("---\n{}\n---\n{}", yaml.trim_end(), post.body);
        write(&self.post_path(slug), text.as_bytes())
    }

    pub fn create(&self, slug: &str, post: &Post, threads: &Threads) -> io::Result<()> {
        if !self.available(slug)? {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                slug.to_owned(),
            ));
        }
        self.save_threads(slug, threads)?;
        if let Err(e) = self.save_post(slug, post) {
            let _ = fs::remove_file(self.threads_path(slug));
            return Err(e);
        }
        Ok(())
    }

    pub fn delete(&self, slug: &str) -> io::Result<()> {
        fs::remove_file(self.post_path(slug))?;
        if self.threads_path(slug).try_exists()? {
            fs::remove_file(self.threads_path(slug))?;
        }
        Ok(())
    }

    pub fn threads(&self, slug: &str) -> io::Result<Threads> {
        // A hand-written Markdown post may not have received any activity yet.
        match read_json(&self.threads_path(slug)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Threads::default()),
            other => other,
        }
    }

    pub fn save_threads(&self, slug: &str, threads: &Threads) -> io::Result<()> {
        write_json(&self.threads_path(slug), threads)
    }
}
