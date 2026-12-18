-- Replace the old fixed-topic table without changing post IDs or foreign-key targets.
CREATE TABLE posts_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    excerpt TEXT NOT NULL,
    body TEXT NOT NULL,
    author TEXT NOT NULL,
    topic TEXT NOT NULL REFERENCES topics(name) COLLATE NOCASE,
    published_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
INSERT INTO topics(name) SELECT DISTINCT topic FROM posts WHERE true ON CONFLICT(name) DO NOTHING;
INSERT INTO posts_new(id,slug,title,excerpt,body,author,topic,published_at)
    SELECT id,slug,title,excerpt,body,author,topic,published_at FROM posts;
-- Keep the old autoincrement high water mark even if newer notes were deleted.
INSERT INTO sqlite_sequence(name,seq)
    SELECT 'posts_new', seq FROM sqlite_sequence WHERE name='posts'
    AND NOT EXISTS(SELECT 1 FROM sqlite_sequence WHERE name='posts_new');
UPDATE sqlite_sequence SET seq=max(seq, (SELECT seq FROM sqlite_sequence WHERE name='posts'))
    WHERE name='posts_new' AND EXISTS(SELECT 1 FROM sqlite_sequence WHERE name='posts');
DROP TABLE posts;
ALTER TABLE posts_new RENAME TO posts;
CREATE INDEX posts_by_date ON posts(published_at DESC, id DESC);
