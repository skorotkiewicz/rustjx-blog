<div align="center">
  <img src="docs/assets/mark.svg" width="84" height="84" alt="RustJX Blog terminal logo">
  <h1>RustJX Blog</h1>
  <p><strong>Your blog. One binary.</strong></p>
  <p>A self-hosted blog server with Markdown posts, threaded discussions, and no database.</p>
  <p>
    <a href="https://www.rust-lang.org/"><img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-b84119?style=flat-square&amp;logo=rust&amp;logoColor=white"></a>
    <a href="https://rustjx.com/"><img alt="Powered by RustJX" src="https://img.shields.io/badge/powered%20by-RustJX-20232a?style=flat-square"></a>
    <a href="README-dev.md#file-storage"><img alt="Storage: Markdown and JSON" src="https://img.shields.io/badge/storage-Markdown%20%2B%20JSON-176345?style=flat-square"></a>
    <a href="https://github.com/skorotkiewicz/rustjx-blog/releases/latest"><img alt="Binaries: Linux, macOS, and Windows" src="https://img.shields.io/badge/binaries-Linux%20%7C%20macOS%20%7C%20Windows-254a99?style=flat-square"></a>
  </p>
  <p><a href="docs/assets/journal.webp">Preview the blog</a> · <a href="https://github.com/skorotkiewicz/rustjx-blog/releases/latest">Releases</a> · <a href="README-dev.md">Developer guide</a></p>
</div>

## Quick start

Download the [latest prebuilt release](https://github.com/skorotkiewicz/rustjx-blog/releases/latest) for Linux, macOS, or Windows (x86-64 or ARM64). Extract it and run `./rustjx-blog` (Linux/macOS) or `.\rustjx-blog.exe` (Windows) from a writable directory. Then open [http://127.0.0.1:8080](http://127.0.0.1:8080). No Rust or Node.js installation is needed for the prebuilt binary.

### Arch Linux (AUR)

Install [`rustjx-blog-bin`](https://aur.archlinux.org/packages/rustjx-blog-bin) with an AUR helper such as `paru`. The package includes a systemd unit. Configure it and start the service with:

```sh
paru -S rustjx-blog-bin
sudoedit /etc/rustjx-blog.env
sudo systemctl enable --now rustjx-blog.service
```

Open [http://127.0.0.1:8080](http://127.0.0.1:8080). The service starts without demo posts, and you can enable publishing by setting `BLOG_EDITOR_PASSWORD` in the environment file before starting it.

### From source

Install stable Rust and Node.js with npm, then run:

```sh
git clone -b fs https://github.com/skorotkiewicz/rustjx-blog.git
cd rustjx-blog
cargo install cargo-rustjx --version 0.3.0 --locked
npm ci
cargo rustjx dev
```

Open [http://127.0.0.1:8080](http://127.0.0.1:8080) to see the sample journal. For an empty blog, set `BLOG_SEED=0` before the first start. To publish, set `BLOG_EDITOR_PASSWORD` to a unique password of at least 16 characters before starting the server, then sign in through **Panel** in the footer.

## What’s inside

- **Markdown publishing** with a browser editor, code highlighting, and a searchable archive.
- **Threaded replies and voting** without reader accounts. Moderate discussions from the blog.
- **Portable storage**: copy `data/` to move your posts, comments, votes, and settings.

See the [developer guide](README-dev.md) for deployment, configuration, and `just` recipes, or browse the [static project site](docs/).
