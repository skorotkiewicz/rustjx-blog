use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

const PAGE_SIZE: i64 = 9;
const COMMENT_PAGE_SIZE: i64 = 30;

#[derive(Debug, Deserialize)]
pub struct PostForm {
    pub csrf: String,
    pub title: String,
    pub excerpt: String,
    pub body: String,
    pub author: String,
    pub topic: String,
}

#[derive(Debug, Serialize)]
pub struct Card {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub author: String,
    pub topic: String,
    pub published_at: String,
    pub minutes: usize,
    pub score: i64,
    pub comment_count: i64,
}

#[derive(Debug, Serialize)]
pub struct Article {
    #[serde(flatten)]
    pub card: Card,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub body: String,
    pub vote: i64,
}

#[derive(Debug, Serialize)]
pub struct Comment {
    pub id: i64,
    pub author: String,
    pub body: String,
    pub created_at: String,
    pub score: i64,
    pub vote: i64,
}

#[derive(Default, Deserialize)]
pub struct ArchiveQuery {
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub sort: String,
    pub page: Option<i64>,
}

#[derive(Serialize)]
pub struct Archive {
    pub notes: Vec<Card>,
    pub feature: Option<Card>,
    pub topic: String,
    pub q: String,
    pub sort: String,
    pub page: i64,
    pub pages: i64,
    pub count: i64,
}

#[derive(Serialize)]
pub struct Discussion {
    pub article: Article,
    pub comments: Vec<Comment>,
    pub page: i64,
    pub pages: i64,
}

const CARD_COLUMNS: &str = "p.slug, p.title, p.excerpt, p.author, p.topic,
    p.published_at, p.body,
    coalesce((SELECT sum(value) FROM post_votes WHERE post_id=p.id), 0) AS score,
    (SELECT count(*) FROM comments WHERE post_id=p.id) AS comment_count";

fn card(row: &Row<'_>) -> rusqlite::Result<Card> {
    let body = row.get_ref(6)?.as_str()?;
    Ok(Card {
        slug: row.get(0)?,
        title: row.get(1)?,
        excerpt: row.get(2)?,
        author: row.get(3)?,
        topic: row.get(4)?,
        published_at: row.get(5)?,
        minutes: body.split_whitespace().count().div_ceil(220).max(1),
        score: row.get(7)?,
        comment_count: row.get(8)?,
    })
}

pub fn prepare(db: &mut Connection) -> rusqlite::Result<()> {
    db.execute_batch(include_str!("schema.sql"))?;
    {
        let tx = db.transaction()?;
        if tx.execute(
            "INSERT OR IGNORE INTO settings VALUES ('default_topics_initialized','1')",
            [],
        )? == 1
        {
            tx.execute("INSERT OR IGNORE INTO topics(name) VALUES ('Life'), ('Craft'), ('Culture'), ('Technology')", [])?;
        }
        tx.commit()?;
    }
    let legacy: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('posts') WHERE name='art')",
        [],
        |row| row.get(0),
    )?;
    if !legacy {
        return Ok(());
    }

    // Rebuilding a referenced table requires this connection-local setting
    // outside the transaction. Re-enable it even if the migration rolls back.
    db.pragma_update(None, "foreign_keys", false)?;
    let migrated = (|| {
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let legacy: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('posts') WHERE name='art')",
            [],
            |row| row.get(0),
        )?;
        if legacy {
            tx.execute_batch(include_str!("migrations/001_topics.sql"))?;
            let invalid: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
                [],
                |row| row.get(0),
            )?;
            if invalid {
                return Err(rusqlite::Error::InvalidQuery);
            }
        }
        tx.commit()
    })();
    db.pragma_update(None, "foreign_keys", true)?;
    migrated
}

pub fn topic_name(db: &Connection, name: &str) -> rusqlite::Result<Option<String>> {
    db.query_row("SELECT name FROM topics WHERE name=?1", [name], |row| {
        row.get(0)
    })
    .optional()
}

pub fn topics(db: &Connection) -> rusqlite::Result<Vec<String>> {
    db.prepare("SELECT name FROM topics ORDER BY name")?
        .query_map([], |row| row.get(0))?
        .collect()
}

pub fn add_topic(db: &Connection, name: &str) -> rusqlite::Result<bool> {
    Ok(db.execute(
        "INSERT INTO topics(name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
        [name],
    )? == 1)
}

#[derive(Serialize)]
pub struct TopicUsage {
    name: String,
    notes: i64,
}

pub fn topic_usage(db: &Connection) -> rusqlite::Result<Vec<TopicUsage>> {
    db.prepare("SELECT t.name, count(p.id) FROM topics t LEFT JOIN posts p ON p.topic=t.name GROUP BY t.name ORDER BY t.name")?
        .query_map([], |row| Ok(TopicUsage { name: row.get(0)?, notes: row.get(1)? }))?.collect()
}

pub enum TopicRemoval {
    Removed,
    Missing,
    InUse,
    Last,
}

pub fn remove_topic(db: &Connection, name: &str) -> rusqlite::Result<TopicRemoval> {
    if db.execute(
        "DELETE FROM topics WHERE name=?1 AND (SELECT count(*) FROM topics)>1
         AND NOT EXISTS(SELECT 1 FROM posts WHERE topic=topics.name)",
        [name],
    )? == 1
    {
        return Ok(TopicRemoval::Removed);
    }
    let in_use: Option<bool> = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM posts WHERE topic=t.name) FROM topics t WHERE t.name=?1",
            [name],
            |row| row.get(0),
        )
        .optional()?;
    Ok(match in_use {
        None => TopicRemoval::Missing,
        Some(true) => TopicRemoval::InUse,
        Some(false) => TopicRemoval::Last,
    })
}

/// Preserve the original featured sample on first startup only.
pub fn initialize_feature(db: &Connection) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO homepage_feature(id,post_id)
        VALUES (1,(SELECT id FROM posts WHERE slug='the-quiet-work-of-paying-attention'))
        ON CONFLICT(id) DO NOTHING",
        [],
    )?;
    Ok(())
}

pub fn featured_slug(db: &Connection) -> rusqlite::Result<Option<String>> {
    db.query_row(
        "SELECT p.slug FROM homepage_feature f JOIN posts p ON p.id=f.post_id WHERE f.id=1",
        [],
        |row| row.get(0),
    )
    .optional()
}

pub fn set_featured(db: &Connection, slug: &str, featured: bool) -> rusqlite::Result<bool> {
    // Unfeaturing an old selection should not clear a more recent selection.
    Ok(db.execute(
        "UPDATE homepage_feature
        SET post_id=CASE WHEN ?2 THEN (SELECT id FROM posts WHERE slug=?1)
                         WHEN post_id=(SELECT id FROM posts WHERE slug=?1) THEN NULL
                         ELSE post_id END
        WHERE id=1 AND EXISTS(SELECT 1 FROM posts WHERE slug=?1)",
        params![slug, featured],
    )? == 1)
}

pub fn archive(db: &Connection, query: ArchiveQuery, home: bool) -> rusqlite::Result<Archive> {
    let topic = topic_name(db, query.topic.trim())?.unwrap_or_default();
    let q: String = query.q.trim().chars().take(100).collect();
    let sort = if query.sort == "top" { "top" } else { "latest" };
    let feature = if home && topic.is_empty() && q.is_empty() && sort == "latest" {
        db.query_row(
            &format!(
                "SELECT {CARD_COLUMNS} FROM posts p WHERE p.id=(SELECT post_id FROM homepage_feature WHERE id=1)"
            ),
            [],
            card,
        )
        .optional()?
    } else {
        None
    };
    let omit = feature.as_ref().map_or("", |p| p.slug.as_str());
    let predicate = "(?1='' OR p.topic=?1) AND (?2='' OR instr(lower(p.title),lower(?2))>0 OR instr(lower(p.excerpt),lower(?2))>0 OR instr(lower(p.body),lower(?2))>0) AND p.slug<>?3";
    let count: i64 = db.query_row(
        &format!("SELECT count(*) FROM posts p WHERE {predicate}"),
        params![topic, q, omit],
        |r| r.get(0),
    )?;
    let pages = count.div_euclid(PAGE_SIZE) + i64::from(count % PAGE_SIZE != 0);
    let pages = pages.max(1);
    let page = query.page.unwrap_or(1).clamp(1, pages);
    let order = if sort == "top" { "score DESC, " } else { "" };
    let mut statement = db.prepare(&format!("SELECT {CARD_COLUMNS} FROM posts p WHERE {predicate} ORDER BY {order}p.published_at DESC, p.id DESC LIMIT ?4 OFFSET ?5"))?;
    let notes = statement
        .query_map(
            params![topic, q, omit, PAGE_SIZE, (page - 1) * PAGE_SIZE],
            card,
        )?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Archive {
        notes,
        feature: (page == 1).then_some(feature).flatten(),
        topic,
        q,
        sort: sort.into(),
        page,
        pages,
        count,
    })
}

pub fn article(db: &Connection, slug: &str, visitor: &str) -> rusqlite::Result<Option<Article>> {
    db.query_row(
        &format!("SELECT {CARD_COLUMNS}, coalesce((SELECT value FROM post_votes WHERE post_id=p.id AND visitor=?2), 0) FROM posts p WHERE p.slug=?1"),
        params![slug, visitor],
        |row| Ok(Article { card: card(row)?, body: row.get(6)?, vote: row.get(9)? }),
    ).optional()
}

pub fn discussion(
    db: &Connection,
    slug: &str,
    visitor: &str,
    page: Option<i64>,
) -> rusqlite::Result<Option<Discussion>> {
    let Some(article) = article(db, slug, visitor)? else {
        return Ok(None);
    };
    let count = article.card.comment_count;
    let pages = (count / COMMENT_PAGE_SIZE + i64::from(count % COMMENT_PAGE_SIZE != 0)).max(1);
    let page = page.unwrap_or(1).clamp(1, pages);
    let mut statement = db.prepare(
        "SELECT c.id, c.author, c.body, c.created_at,
        coalesce((SELECT sum(value) FROM comment_votes WHERE comment_id=c.id), 0),
        coalesce((SELECT value FROM comment_votes WHERE comment_id=c.id AND visitor=?2), 0)
        FROM comments c JOIN posts p ON p.id=c.post_id WHERE p.slug=?1
        ORDER BY c.id DESC LIMIT ?3 OFFSET ?4",
    )?;
    let comments = statement
        .query_map(
            params![
                slug,
                visitor,
                COMMENT_PAGE_SIZE,
                (page - 1) * COMMENT_PAGE_SIZE
            ],
            |row| {
                Ok(Comment {
                    id: row.get(0)?,
                    author: row.get(1)?,
                    body: row.get(2)?,
                    created_at: row.get(3)?,
                    score: row.get(4)?,
                    vote: row.get(5)?,
                })
            },
        )?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(Discussion {
        article,
        comments,
        page,
        pages,
    }))
}

pub fn comment(
    db: &Connection,
    slug: &str,
    author: &str,
    body: &str,
) -> rusqlite::Result<Option<i64>> {
    db.query_row("INSERT INTO comments(post_id, author, body) SELECT id, ?2, ?3 FROM posts WHERE slug=?1 RETURNING id", params![slug, author, body], |r| r.get(0)).optional()
}

pub fn vote(
    db: &Connection,
    slug: &str,
    comment: Option<i64>,
    visitor: &str,
    value: i64,
) -> rusqlite::Result<bool> {
    let (table, key, id) = match comment {
        Some(comment) => ("comment_votes", "comment_id", db.query_row(
            "SELECT c.id FROM comments c JOIN posts p ON p.id=c.post_id WHERE p.slug=?1 AND c.id=?2", params![slug, comment], |r| r.get::<_, i64>(0),
        ).optional()?),
        None => ("post_votes", "post_id", db.query_row("SELECT id FROM posts WHERE slug=?1", [slug], |r| r.get(0)).optional()?),
    };
    let Some(id) = id else { return Ok(false) };
    if value == 0 {
        db.execute(
            &format!("DELETE FROM {table} WHERE {key}=?1 AND visitor=?2"),
            params![id, visitor],
        )?;
    } else {
        db.execute(
            &format!(
                "INSERT INTO {table}({key},visitor,value) VALUES (?1,?2,?3)
            ON CONFLICT({key},visitor) DO UPDATE SET value=excluded.value"
            ),
            params![id, visitor, value],
        )?;
    }
    Ok(true)
}

pub fn remove_comment(db: &Connection, slug: &str, id: i64) -> rusqlite::Result<bool> {
    Ok(db.execute(
        "DELETE FROM comments WHERE id=?2 AND post_id=(SELECT id FROM posts WHERE slug=?1)",
        params![slug, id],
    )? == 1)
}

pub fn remove_post(db: &Connection, slug: &str) -> rusqlite::Result<bool> {
    Ok(db.execute("DELETE FROM posts WHERE slug=?1", [slug])? == 1)
}

fn slug_base(title: &str) -> String {
    let parts: Vec<_> = title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let candidate = parts.join("-").to_ascii_lowercase();
    let candidate = &candidate[..candidate.len().min(72)];
    let candidate = candidate.trim_end_matches('-');
    if candidate.is_empty() {
        "note".into()
    } else {
        candidate.into()
    }
}

pub fn save(
    db: &Connection,
    existing: Option<String>,
    form: PostForm,
) -> rusqlite::Result<Option<String>> {
    let fields = params![
        form.title.trim(),
        form.excerpt.trim(),
        form.body.trim(),
        form.author.trim(),
        form.topic
    ];
    if let Some(slug) = existing {
        db.query_row("UPDATE posts SET title=?1, excerpt=?2, body=?3, author=?4, topic=?5 WHERE slug=?6 RETURNING slug",
            rusqlite::params_from_iter(fields.iter().copied().chain([&slug as &dyn rusqlite::ToSql])), |r| r.get(0)).optional()
    } else {
        let base = slug_base(&form.title);
        let mut slug = base.clone();
        let mut suffix = 2;
        loop {
            let inserted = db.query_row("INSERT INTO posts(title,excerpt,body,author,topic,slug) VALUES (?1,?2,?3,?4,?5,?6)
                ON CONFLICT(slug) DO NOTHING RETURNING slug",
                rusqlite::params_from_iter(fields.iter().copied().chain([&slug as &dyn rusqlite::ToSql])), |r| r.get(0)).optional()?;
            if inserted.is_some() {
                return Ok(inserted);
            }
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }
    }
}
