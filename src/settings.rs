use serde::{Deserialize, Serialize};
use std::io;

use crate::{posts, storage::Store};

// Unlike Site, this file also holds private editor and storage state.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub site: Site,
    pub default_author: String,
    pub topics: Vec<String>,
    pub featured_slug: Option<String>,
    pub last_post_id: i64,
    pub last_comment_id: i64,
    pub demo_seeded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            site: Site::default(),
            default_author: String::new(),
            topics: ["Craft", "Culture", "Life", "Technology"]
                .map(String::from)
                .into(),
            featured_slug: None,
            last_post_id: 0,
            last_comment_id: 0,
            demo_seeded: false,
        }
    }
}

impl Settings {
    pub fn topic(&self, name: &str) -> Option<&String> {
        self.topics.iter().find(|t| t.eq_ignore_ascii_case(name))
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    #[default]
    Auto,
    Light,
    Dark,
}

// Only public settings belong here: these are also sent to the React pages.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    pub branding: Branding,
    pub color_mode: ColorMode,
    pub notes_per_page: i64,
    pub threads_per_page: i64,
    pub reply_depth: i64,
    pub comments_open: bool,
    pub post_votes: bool,
    pub comment_votes: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Branding {
    pub name: String,
    pub mark: String,
    pub tagline: String,
    pub description: String,
    pub home_label: String,
    pub archive_label: String,
    pub intro: String,
    pub archive_title: String,
    pub archive_intro: String,
    pub feature_link: String,
    pub discussion_label: String,
    #[serde(default = "default_discussion_heading")]
    pub discussion_heading: String,
    pub comment_prompt: String,
    pub footer: String,
    pub accent: String,
}

fn default_discussion_heading() -> String {
    "Discussion".into()
}

impl Default for Site {
    fn default() -> Self {
        Self {
            branding: Branding {
                name: "Margin Notes".into(),
                mark: ">_".into(),
                tagline: "An independent journal".into(),
                description: "An independent journal about the things we notice, make, and keep.".into(),
                home_label: "Journal".into(),
                archive_label: "Archive".into(),
                intro: "An independent journal for curious people. Notes on life, craft, culture, and the internet.".into(),
                archive_title: "The archive".into(),
                archive_intro: "Browse essays on life, craft, culture, and the internet.".into(),
                feature_link: "Read the essay".into(),
                discussion_label: "In the margins".into(),
                discussion_heading: default_discussion_heading(),
                comment_prompt: "What did this note bring to mind?".into(),
                footer: "Built with RustJX.".into(),
                accent: "blue".into(),
            },
            color_mode: ColorMode::Auto,
            notes_per_page: 9,
            threads_per_page: 30,
            reply_depth: posts::MAX_REPLY_DEPTH,
            comments_open: true,
            post_votes: true,
            comment_votes: true,
        }
    }
}

impl Site {
    pub fn valid_limits(&self) -> bool {
        (1..=50).contains(&self.notes_per_page)
            && (1..=50).contains(&self.threads_per_page)
            && (0..=posts::MAX_REPLY_DEPTH).contains(&self.reply_depth)
    }

    pub fn save(self, store: &Store, author: String) -> io::Result<()> {
        let mut settings = store.settings()?;
        settings.site = self;
        settings.default_author = author;
        store.save_settings(&settings)
    }
}

#[derive(Deserialize)]
pub struct SettingsForm {
    pub csrf: String,
    default_author: String,
    #[serde(flatten)]
    branding: Branding,
    #[serde(default)]
    color_mode: ColorMode,
    notes_per_page: i64,
    threads_per_page: i64,
    reply_depth: i64,
    comments_open: bool,
    post_votes: bool,
    comment_votes: bool,
}

impl SettingsForm {
    pub fn validate(self) -> Result<(Site, String), &'static str> {
        let mut b = self.branding;
        let mut author = self.default_author;
        for (text, max, required) in [
            (&mut b.name, 60, true),
            (&mut b.mark, 6, false),
            (&mut b.tagline, 100, false),
            (&mut b.description, 320, false),
            (&mut b.home_label, 24, true),
            (&mut b.archive_label, 24, true),
            (&mut b.intro, 500, false),
            (&mut b.archive_title, 100, true),
            (&mut b.archive_intro, 500, false),
            (&mut b.feature_link, 60, true),
            (&mut b.discussion_label, 60, false),
            (&mut b.discussion_heading, 60, false),
            (&mut b.comment_prompt, 160, false),
            (&mut b.footer, 200, false),
            (&mut author, 60, false),
        ] {
            *text = text.trim().to_owned();
            if (required && text.is_empty()) || text.chars().count() > max || text.contains('\0') {
                return Err("Check the required settings and text lengths before saving.");
            }
        }
        if !matches!(b.accent.as_str(), "blue" | "green" | "plum" | "rust") {
            return Err("Choose one of the listed accent colors.");
        }
        let site = Site {
            branding: b,
            color_mode: self.color_mode,
            notes_per_page: self.notes_per_page,
            threads_per_page: self.threads_per_page,
            reply_depth: self.reply_depth,
            comments_open: self.comments_open,
            post_votes: self.post_votes,
            comment_votes: self.comment_votes,
        };
        if !site.valid_limits() {
            return Err("Use 1–50 notes or threads per page and 0–5 reply levels.");
        }
        Ok((site, author))
    }
}
