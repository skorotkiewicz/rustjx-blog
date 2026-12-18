# Margin Notes

A server-rendered blog built with RustJX, React, and Axum, backed by Markdown and JSON files. The journal includes a searchable, filterable archive, threaded post discussions, and up/down voting on both posts and comments. Reading, voting, commenting, and editing all work without client-side JavaScript.

## Run locally

Use stable Rust, npm, and the RustJX CLI. If the CLI isn't installed, run `cargo install cargo-rustjx --locked` (or install from the local checkout with `cargo install --locked --path resources/rustjx/cli`).

```sh
npm install
cargo rustjx dev
```

Open [http://127.0.0.1:8080](http://127.0.0.1:8080). The app creates `data/` and seeds it with sample essays and a comment by default. Comments, votes, and published notes survive restarts. Clearing cookies resets a browser's voting identity; this is one vote per browser cookie, not one vote per person.

To enable site settings, publishing, and moderation, set a strong, unique editor password of at least 16 characters before starting the server. For example, from Bash or Zsh:

```sh
export BLOG_EDITOR_PASSWORD="$(openssl rand -hex 24)"
printf '%s\n' "$BLOG_EDITOR_PASSWORD"
cargo rustjx dev
```

## Admin panel

Open [Panel](http://127.0.0.1:8080/editor) from the footer and sign in with the editor password. You’ll land in the editor. Once signed in, you’ll find **Editor** and **Admin** in the header. They share a session. Choose **Save settings** to apply all sections immediately. Settings persist in `settings.json` across restarts.

- **Site & search**: change the site name, browser title tagline, meta description, and default author. The meta description is used for the homepage and archive, including their Open Graph descriptions. Individual notes use their own summaries.
- **Appearance**: customize the logo text, accent color, navigation labels, and footer. **Color mode** lets readers choose System, Light, or Dark in the header by default. The browser remembers explicit choices in a cookie for a year; System clears it and follows the device. Choose **Light only** or **Dark only** to hide the switch and override reader preferences without deleting them.
- **Homepage & archive**: edit the visible introductions, archive heading, featured note link text, and number of notes per page.
- **Discussion**: edit the small label and heading separately. Clear either field to hide that line without hiding comments. You can also control new comments, note and comment votes, thread pagination, reply depth, and comment prompts. Set depth to zero for top-level comments only. Closing comments or lowering depth preserves existing threads. Disabling voting keeps existing votes.
- **Topics** (`/admin#topics`): add topics for the editor and archive filters, or remove unused topics. Move assigned notes to another topic before removing it. Keep at least one topic. Topic changes take effect immediately and reload the page, so save other settings first.

Data directory, seeding, the password, and server addresses remain deployment settings. They are not editable through the browser.

## Publishing

Sign in at `/editor` to publish, edit, or delete notes. Enter your name in **Author** when publishing a new note. The editor remembers the last published byline for the next new note. Editing an existing note does not change that default. To feature a post, open it in the editor and click **Feature on homepage**. Only one post is featured at a time; **Remove feature** leaves the homepage without a featured post. To remove a comment, sign in and open its article. Editor sessions expire after eight hours or when the server restarts. Posts, comments, and replies support Markdown (including tables, task lists, and footnotes). Specify a language on a fenced code block (for example, `rust`) for syntax highlighting. Raw HTML is displayed as text, and unsafe URLs are removed. Comments do not load embedded images. Click **Reply** beneath a comment to start or continue a thread. Replies can nest up to five levels; moderating a parent comment preserves its replies.

## File storage

- `data/posts/<slug>.md` — YAML front matter followed by the Markdown body. The filename sets the URL. Editing a title in the editor keeps the slug and publication date.
- `data/comments/<slug>.json` — post votes and a `comments` array. Each comment has its own `votes` and nested `replies`. Newest threads come first, with replies in chronological order.
- `data/settings.json` — site settings, topics, default author, featured slug, ID counters and seeding state. The editor password stays in the environment.

For example, `data/posts/a-quiet-morning.md` is served at `/blog/a-quiet-morning`:

```markdown
---
title: A quiet morning
date: 2026-06-08T12:00:00Z
topic: Life
author: Ellis Reed
excerpt: Notes from the garden.
---
I spent the morning **outside**.
```

You can also write Markdown files by hand. Use a URL-safe slug (letters, digits, hyphens or underscores), a UTC date as above and a topic from settings. `excerpt` and the editor-generated `id` are optional for new files. A missing comments file counts as an empty discussion until the first comment or vote. Keep the data directory private: vote records contain visitor IDs. Use one server process per directory and stop it before making manual changes to avoid conflicting writes.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `BLOG_DATA_DIR` | `data` | Directory for all blog files; keep it on a writable persistent volume. |
| `BLOG_SEED` | enabled | Set to `0` on every start to skip the one-time demo content. |
| `BLOG_EDITOR_PASSWORD` | unset | Leave unset to disable admin and editor access. |
| `RUSTJX_ADDR` | `127.0.0.1:8080` | Listen address. |
| `RUSTJX_PUBLIC_URL` | local listen URL | Canonical origin. Required for wildcard listeners. An HTTPS URL enables Secure cookies. |

For a public deployment, use HTTPS with a reverse proxy, set `RUSTJX_PUBLIC_URL` to the public HTTPS origin, add request and rate limits for comments, votes and login, and back up the entire data directory with the server stopped. This is a single-editor, single-instance app, not an account or anti-spam system.

### Run as a Linux service (systemd)

If you installed the [Arch package](#arch-linux--aur), the unit and environment file are already installed. Otherwise, build with `cargo rustjx build` and install the [example unit](examples/systemd/rustjx-blog.service) from the checkout as shown below. Linux release archives also provide the binary and both systemd templates.

```sh
sudo install -m 0755 target/release/rustjx-blog /usr/local/bin/rustjx-blog
sudo install -m 0644 examples/systemd/rustjx-blog.service /etc/systemd/system/rustjx-blog.service

# First install only; don't overwrite an existing settings file.
sudo install -m 0600 examples/systemd/rustjx-blog.env.example /etc/rustjx-blog.env
sudoedit /etc/rustjx-blog.env

sudo systemctl daemon-reload
sudo systemctl enable --now rustjx-blog.service
sudo journalctl -u rustjx-blog.service -f
```

The service starts on `127.0.0.1:8080` with no demo posts. It runs under a systemd-managed user and stores data in `/var/lib/rustjx-blog`. Keep the environment file root-owned, and set `BLOG_EDITOR_PASSWORD` there if you want the editor. For public access, point your HTTPS reverse proxy at `127.0.0.1:8080` and set `RUSTJX_PUBLIC_URL` to the public HTTPS origin. Use that origin in the browser once it’s configured.

Run `sudo systemctl restart rustjx-blog.service` after changing the environment file or replacing the binary. Stop the service and back up the state directory as root before moving it or editing files by hand.

## Prebuilt binaries

Choose your OS and CPU from [GitHub Releases](https://github.com/skorotkiewicz/rustjx-blog/releases). The workflow targets Linux (GNU/glibc), macOS, and Windows on x86-64 and ARM64. Extract the `.tar.gz` (Linux/macOS) or `.zip` (Windows) and run `./rustjx-blog` or `.\rustjx-blog.exe` from a writable directory. Open [http://127.0.0.1:8080](http://127.0.0.1:8080). You don’t need Rust or Node.js installed to run the binary. Release archives have a companion `SHA256SUMS` file.

To publish a release, tag a commit containing the release workflow and push the tag:

```sh
git tag -a v0.1.1 -m "RustJX Blog v0.1.1"
git push origin v0.1.1
```

Tags beginning with `v` trigger a release after all six packaged builds pass their startup checks. Tags such as `v0.2.0-rc.1` produce prereleases. The workflow can also be run manually to build artifacts without publishing.

On the `fs` branch, you can run `just add-tag` after committing the updated `Cargo.toml` version. It reads the version from the committed `Cargo.toml` and stops before pushing if the tag already exists locally. Otherwise, it pushes `fs` and creates and pushes an annotated `v<version>` tag. It does not stage, commit, or push local edits. `just remove-tag v0.1.1` deletes that tag locally and on `origin`; omit the tag to choose with `fzf`. Removing a tag does not roll back an already-published release or AUR package.

### Arch Linux / AUR

The [`rustjx-blog-bin` PKGBUILD](arch/PKGBUILD) installs the prebuilt Linux binary as `/usr/bin/rustjx-blog` on x86-64 or ARM64. The checked-in PKGBUILD is a template. To build it locally, install `base-devel` and `pacman-contrib`, set `pkgver` to a published version whose release archive includes the systemd templates (without the `v` prefix), then run as a regular user:

```sh
cd arch
updpkgsums
makepkg -si
```

The `aur-publish` job runs after a successful GitHub Release for a stable `vMAJOR.MINOR.PATCH` tag. It sets `pkgver` from the tag, resets `pkgrel` to `1`, and regenerates both architecture checksums and `.SRCINFO`. Prereleases and manual builds don’t publish to AUR. Add `AUR_USERNAME`, `AUR_EMAIL`, and `AUR_SSH_PRIVATE_KEY` under **Settings → Secrets and variables → Actions**. The private key must match a public key registered to the AUR account that will create or maintain `rustjx-blog-bin`.

The package installs the executable, MIT license, systemd unit, and a root-only `/etc/rustjx-blog.env`. Pacman preserves local changes to the environment file during upgrades. The package does not start or enable the service automatically. To configure and start it:

```sh
sudoedit /etc/rustjx-blog.env
sudo systemctl enable --now rustjx-blog.service
```

The packaged unit uses `/usr/bin/rustjx-blog` and keeps blog data in `/var/lib/rustjx-blog`.

## Build and test

```sh
cargo rustjx check    # Check TypeScript
cargo rustjx build    # Bundle React/CSS and compile the release binary
cargo test --locked   # Run the blog integration tests (assets must be built first)
```

If you use [just](https://just.systems/), run `just` to list the development recipes:

```sh
just setup         # Install the RustJX CLI and npm dependencies
just dev           # Build the frontend and serve the blog locally
just verify        # Check formatting, TypeScript, Clippy, and tests
just build         # Build the standalone release binary
just docs         # Preview docs/ on http://127.0.0.1:8000 (Python 3)
```

Checks reuse the generated frontend assets, or build them if missing. After frontend changes, run `just dev` or `just build` to refresh the assets used by the integration tests. To try the app without touching your usual data, run `BLOG_DATA_DIR=data/dev-empty BLOG_SEED=0 just dev` (Bash or Zsh).

The release executable is `target/release/rustjx-blog`. Release builds use ThinLTO and strip symbols to keep the portable binary smaller; development builds are unchanged. Page components and their sibling Rust loaders live under `app/`. Static HTML generation is disabled so that posts and discussions always reflect persisted changes.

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
