# Margin Notes

A server-rendered blog built with RustJX, React, Axum, and SQLite. The journal includes a searchable, filterable archive, threaded post discussions, and up/down voting on both posts and comments. Reading, voting, commenting, and editing all work without client-side JavaScript.

## Run locally

Use stable Rust, npm, and the RustJX CLI. If the CLI isn't installed, run `cargo install cargo-rustjx --locked` (or install from the local checkout with `cargo install --locked --path resources/rustjx/cli`).

```sh
npm install
cargo rustjx dev
```

Open [http://127.0.0.1:8080](http://127.0.0.1:8080). The app creates `data/blog.sqlite3` and seeds it with sample essays and a comment by default. Comments, votes, and published notes survive restarts. Clearing cookies resets a browser's voting identity; this is one vote per browser cookie, not one vote per person.

To enable site settings, publishing, and moderation, set a strong, unique editor password of at least 16 characters before starting the server. For example, from Bash or Zsh:

```sh
export BLOG_EDITOR_PASSWORD="$(openssl rand -hex 24)"
printf '%s\n' "$BLOG_EDITOR_PASSWORD"
cargo rustjx dev
```

## Admin panel

Open [Admin](http://127.0.0.1:8080/admin) from the footer and sign in with the editor password. The panel and `/editor` share a session. Choose **Save settings** to apply all sections immediately. Settings persist in SQLite across restarts. Until the first save, existing blogs keep their original defaults.

- **Site & search**: change the site name, browser title tagline, meta description, and default author. The meta description is used for the homepage and archive, including their Open Graph descriptions. Individual notes use their own summaries.
- **Appearance**: customize the logo text, accent color, navigation labels, and footer.
- **Homepage & archive**: edit the visible introductions, archive heading, featured note link text, and number of notes per page.
- **Discussion**: edit the small label and heading separately. Clear either field to hide that line without hiding comments. You can also control new comments, note and comment votes, thread pagination, reply depth, and comment prompts. Set depth to zero for top-level comments only. Closing comments or lowering depth preserves existing threads. Disabling voting keeps existing votes.
- **Topics** (`/admin#topics`): add topics for the editor and archive filters, or remove unused topics. Move assigned notes to another topic before removing it. Keep at least one topic. Topic changes take effect immediately and reload the page, so save other settings first.

Database location, seeding, the password, and server addresses remain deployment settings. They are not editable through the browser.

## Publishing

Sign in at `/editor` to publish, edit, or delete notes. Enter your name in **Author** when publishing a new note. The editor remembers the last published byline for the next new note. Editing an existing note does not change that default. To feature a post, open it in the editor and click **Feature on homepage**. Only one post is featured at a time; **Remove feature** leaves the homepage without a featured post. To remove a comment, sign in and open its article. Editor sessions expire after eight hours or when the server restarts. Posts support Markdown (including tables, task lists, and footnotes). Specify a language on a fenced code block (for example, `rust`) for syntax highlighting. Raw HTML is displayed as text, and unsafe URLs are removed. Comments remain plain text. Click **Reply** beneath a comment to start or continue a thread. Replies can nest up to five levels; moderating a parent comment preserves its replies.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `BLOG_DB` | `data/blog.sqlite3` | SQLite file path; keep it on a writable persistent volume. |
| `BLOG_SEED` | enabled | Set to `0` to skip inserting the demo content. Set it consistently if you want to keep a database unseeded. |
| `BLOG_EDITOR_PASSWORD` | unset | Leave unset to disable admin and editor access. |
| `RUSTJX_ADDR` | `127.0.0.1:8080` | Listen address. |
| `RUSTJX_PUBLIC_URL` | local listen URL | Canonical origin. Required for wildcard listeners. An HTTPS URL enables Secure cookies. |

For a public deployment, use HTTPS with a reverse proxy, set `RUSTJX_PUBLIC_URL` to the public HTTPS origin, add request and rate limits for comments, votes and login, and back up SQLite using its backup API or with the server stopped. This is a single-editor, single-instance app, not an account or anti-spam system.

## Build and test

```sh
cargo rustjx check    # Check TypeScript
cargo rustjx build    # Bundle React/CSS and compile the release binary
cargo test --locked   # Run the blog integration tests (assets must be built first)
```

The release executable is `target/release/rustjx-demo`. Page components and their sibling Rust loaders live under `app/`. New databases use `src/schema.sql`; the migration under `src/migrations/` upgrades older databases automatically without losing notes, comments, or votes. Static HTML generation is disabled so that posts and discussions always reflect persisted changes.

### Markdown example

````markdown
## A tiny Rust example

This is **Markdown** with a highlighted code block:

```rust
fn main() {
    println!("Hello, Margin Notes!");
}
```
````
