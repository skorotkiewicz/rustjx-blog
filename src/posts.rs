use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::settings::Site;

pub const MAX_REPLY_DEPTH: i64 = 5;

#[derive(Debug, Deserialize)]
pub struct PostForm {
    pub csrf: String,
    pub title: String,
    #[serde(default)]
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
    pub deleted: bool,
    pub can_reply: bool,
    pub replies: Vec<Comment>,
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
    (SELECT count(*) FROM comments WHERE post_id=p.id AND deleted=0) AS comment_count";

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
    migrate_posts(db)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let has_replies: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('comments') WHERE name='parent_id')",
        [],
        |row| row.get(0),
    )?;
    if !has_replies {
        tx.execute_batch(include_str!("migrations/002_comment_replies.sql"))?;
    }
    tx.execute_batch("CREATE INDEX IF NOT EXISTS comments_by_thread ON comments(post_id,parent_id,id DESC); DROP INDEX IF EXISTS comments_by_post;")?;
    tx.commit()
}

fn migrate_posts(db: &mut Connection) -> rusqlite::Result<()> {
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

pub fn default_author(db: &Connection) -> rusqlite::Result<String> {
    Ok(db
        .query_row(
            "SELECT value FROM settings WHERE key='default_author'",
            [],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or_default())
}

pub fn remember_author(db: &Connection, author: &str) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO settings(key,value) VALUES ('default_author',?1)
        ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        [author],
    )?;
    Ok(())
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

pub fn archive(
    db: &Connection,
    query: ArchiveQuery,
    home: bool,
    site: &Site,
) -> rusqlite::Result<Archive> {
    let topic = topic_name(db, query.topic.trim())?.unwrap_or_default();
    let q: String = query.q.trim().chars().take(100).collect();
    let sort = if site.post_votes && query.sort == "top" {
        "top"
    } else {
        "latest"
    };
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
    let pages = count.div_euclid(site.notes_per_page) + i64::from(count % site.notes_per_page != 0);
    let pages = pages.max(1);
    let page = query.page.unwrap_or(1).clamp(1, pages);
    let order = if sort == "top" { "score DESC, " } else { "" };
    let mut statement = db.prepare(&format!("SELECT {CARD_COLUMNS} FROM posts p WHERE {predicate} ORDER BY {order}p.published_at DESC, p.id DESC LIMIT ?4 OFFSET ?5"))?;
    let notes = statement
        .query_map(
            params![
                topic,
                q,
                omit,
                site.notes_per_page,
                (page - 1) * site.notes_per_page
            ],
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

fn post_id(db: &Connection, slug: &str) -> rusqlite::Result<Option<i64>> {
    db.query_row("SELECT id FROM posts WHERE slug=?1", [slug], |r| r.get(0))
        .optional()
}

/// Returns the top-level comment and the number of edges from the target to it.
fn thread_root(db: &Connection, post: i64, target: i64) -> rusqlite::Result<Option<(i64, i64)>> {
    db.query_row(
        "WITH RECURSIVE path(id,parent_id,depth) AS (
        SELECT id,parent_id,0 FROM comments WHERE post_id=?1 AND id=?2
        UNION ALL
        SELECT c.id,c.parent_id,p.depth+1 FROM path p JOIN comments c ON c.id=p.parent_id
        WHERE c.post_id=?1 AND p.depth<?3
    ) SELECT id,depth FROM path WHERE parent_id IS NULL",
        params![post, target, MAX_REPLY_DEPTH],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

pub fn discussion(
    db: &Connection,
    slug: &str,
    visitor: &str,
    page: Option<i64>,
    focus: Option<i64>,
    site: &Site,
) -> rusqlite::Result<Option<Discussion>> {
    let Some(article) = article(db, slug, visitor)? else {
        return Ok(None);
    };
    let Some(post) = post_id(db, slug)? else {
        return Ok(None);
    };
    let count: i64 = db.query_row(
        "SELECT count(*) FROM comments WHERE post_id=?1 AND parent_id IS NULL",
        [post],
        |r| r.get(0),
    )?;
    let pages =
        (count / site.threads_per_page + i64::from(count % site.threads_per_page != 0)).max(1);
    let mut page = page.unwrap_or(1).clamp(1, pages);
    if let Some(target) = focus
        && let Some((root, _)) = thread_root(db, post, target)?
    {
        let newer: i64 = db.query_row(
            "SELECT count(*) FROM comments WHERE post_id=?1 AND parent_id IS NULL AND id>?2",
            params![post, root],
            |r| r.get(0),
        )?;
        page = newer / site.threads_per_page + 1;
    }
    let mut statement = db.prepare("WITH RECURSIVE thread(id,depth) AS (
        SELECT id,0 FROM (SELECT id FROM comments WHERE post_id=?1 AND parent_id IS NULL ORDER BY id DESC LIMIT ?3 OFFSET ?4)
        UNION ALL
        SELECT c.id,t.depth+1 FROM thread t JOIN comments c ON c.post_id=?1 AND c.parent_id=t.id WHERE t.depth<?5
    )
    SELECT c.id,c.author,c.body,c.created_at,c.parent_id,c.deleted,t.depth,
        coalesce((SELECT sum(value) FROM comment_votes WHERE comment_id=c.id),0),
        coalesce((SELECT value FROM comment_votes WHERE comment_id=c.id AND visitor=?2),0)
    FROM thread t JOIN comments c ON c.id=t.id ORDER BY c.id DESC")?;
    let mut rows = statement.query(params![
        post,
        visitor,
        site.threads_per_page,
        (page - 1) * site.threads_per_page,
        MAX_REPLY_DEPTH
    ])?;
    let mut children = HashMap::<i64, Vec<Comment>>::new();
    let mut comments = Vec::new();
    // Parents are created first and have smaller IDs. Walk backwards so each
    // comment's children are ready before the comment is attached to its parent.
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let deleted: bool = row.get(5)?;
        let depth: i64 = row.get(6)?;
        let mut replies = children.remove(&id).unwrap_or_default();
        replies.reverse();
        let comment = Comment {
            id,
            author: row.get(1)?,
            body: row.get(2)?,
            created_at: row.get(3)?,
            deleted,
            can_reply: site.comments_open && !deleted && depth < site.reply_depth,
            score: row.get(7)?,
            vote: row.get(8)?,
            replies,
        };
        if let Some(parent) = row.get::<_, Option<i64>>(4)? {
            children.entry(parent).or_default().push(comment);
        } else {
            comments.push(comment);
        }
    }
    Ok(Some(Discussion {
        article,
        comments,
        page,
        pages,
    }))
}

pub enum CommentWrite {
    Created(i64),
    Missing,
    DepthLimit,
    Closed,
}

pub fn comment(
    db: &Connection,
    slug: &str,
    author: &str,
    body: &str,
    parent: Option<i64>,
) -> rusqlite::Result<CommentWrite> {
    let site = Site::load(db)?;
    if !site.comments_open {
        return Ok(CommentWrite::Closed);
    }
    let Some(post) = post_id(db, slug)? else {
        return Ok(CommentWrite::Missing);
    };
    if let Some(parent) = parent {
        let available: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM comments WHERE id=?1 AND post_id=?2 AND deleted=0)",
            params![parent, post],
            |r| r.get(0),
        )?;
        if !available {
            return Ok(CommentWrite::Missing);
        }
        let Some((_, depth)) = thread_root(db, post, parent)? else {
            return Ok(CommentWrite::Missing);
        };
        if depth >= site.reply_depth {
            return Ok(CommentWrite::DepthLimit);
        }
    }
    db.query_row(
        "INSERT INTO comments(post_id,author,body,parent_id) VALUES (?1,?2,?3,?4) RETURNING id",
        params![post, author, body, parent],
        |r| r.get(0),
    )
    .map(CommentWrite::Created)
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
            "SELECT c.id FROM comments c JOIN posts p ON p.id=c.post_id WHERE p.slug=?1 AND c.id=?2 AND c.deleted=0", params![slug, comment], |r| r.get::<_, i64>(0),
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
    let tx = db.unchecked_transaction()?;
    let Some((post, parent, has_replies)) = tx.query_row(
        "SELECT c.post_id,c.parent_id,EXISTS(SELECT 1 FROM comments WHERE post_id=c.post_id AND parent_id=c.id)
         FROM comments c JOIN posts p ON p.id=c.post_id WHERE p.slug=?1 AND c.id=?2 AND c.deleted=0", params![slug,id],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, bool>(2)?)),
    ).optional()? else { return Ok(false) };
    if has_replies {
        tx.execute(
            "UPDATE comments SET deleted=1,author='',body='' WHERE id=?1",
            [id],
        )?;
        tx.execute("DELETE FROM comment_votes WHERE comment_id=?1", [id])?;
    } else {
        tx.execute("DELETE FROM comments WHERE id=?1", [id])?;
        let mut parent = parent;
        // A removed ancestor is only needed while it still has replies.
        while let Some(id) = parent {
            parent = tx.query_row("DELETE FROM comments WHERE id=?1 AND post_id=?2 AND deleted=1
                AND NOT EXISTS(SELECT 1 FROM comments WHERE post_id=?2 AND parent_id=?1) RETURNING parent_id",
                params![id,post], |r| r.get::<_, Option<i64>>(0)).optional()?.flatten();
        }
    }
    tx.commit()?;
    Ok(true)
}

pub fn remove_post(db: &Connection, slug: &str) -> rusqlite::Result<bool> {
    Ok(db.execute("DELETE FROM posts WHERE slug=?1", [slug])? == 1)
}

fn slug_base(title: &str) -> String {
    // slugify emits ASCII, so the byte limit cannot split a character.
    let mut candidate = slug::slugify(title);
    candidate.truncate(72);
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
        let tx = db.unchecked_transaction()?;
        let base = slug_base(&form.title);
        let mut slug = base.clone();
        let mut suffix = 2;
        loop {
            let inserted = tx.query_row("INSERT INTO posts(title,excerpt,body,author,topic,slug) VALUES (?1,?2,?3,?4,?5,?6)
                ON CONFLICT(slug) DO NOTHING RETURNING slug",
                rusqlite::params_from_iter(fields.iter().copied().chain([&slug as &dyn rusqlite::ToSql])), |r| r.get(0)).optional()?;
            if inserted.is_some() {
                remember_author(&tx, form.author.trim())?;
                tx.commit()?;
                return Ok(inserted);
            }
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }
    }
}
