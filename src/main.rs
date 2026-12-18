mod blog;
mod markdown;
mod posts;
mod seed;
mod settings;

use axum::{Extension, Router};
use blog::Blog;
use std::{io, path::PathBuf};
use url::Url;

fn router(blog: Blog, origin: Url) -> io::Result<Router> {
    Ok(blog::mount(rustjx::app!())
        .try_into_router(origin)?
        .layer(Extension(blog)))
}

fn main() -> io::Result<()> {
    let address = std::env::var("RUSTJX_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let db = std::env::var_os("BLOG_DB")
        .map_or_else(|| PathBuf::from("data/blog.sqlite3"), PathBuf::from);
    if let Some(parent) = db.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let password = match std::env::var("BLOG_EDITOR_PASSWORD") {
        Ok(value) if value.chars().count() >= 16 => Some(value),
        Ok(_) => {
            return Err(io::Error::other(
                "BLOG_EDITOR_PASSWORD must be at least 16 characters",
            ));
        }
        Err(std::env::VarError::NotPresent) => None,
        Err(err) => return Err(io::Error::other(err)),
    };
    let blog_connection = Blog::open(&db, std::env::var("BLOG_SEED").as_deref() != Ok("0"))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(rustjx::SSR_STACK_SIZE)
        .build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind(address).await?;
        let local = listener.local_addr()?;
        let public_url = match std::env::var("RUSTJX_PUBLIC_URL") {
            Ok(value) => value,
            Err(std::env::VarError::NotPresent) if !local.ip().is_unspecified() => {
                format!("http://{local}")
            }
            Err(std::env::VarError::NotPresent) => {
                return Err(io::Error::other(
                    "Set RUSTJX_PUBLIC_URL when listening on a wildcard address",
                ));
            }
            Err(err) => return Err(io::Error::other(err)),
        };
        let origin = Url::parse(&public_url).map_err(io::Error::other)?;
        if !matches!(origin.scheme(), "http" | "https")
            || origin.path() != "/"
            || origin.query().is_some()
            || origin.fragment().is_some()
        {
            return Err(io::Error::other(
                "RUSTJX_PUBLIC_URL must be an HTTP(S) origin with no subpath",
            ));
        }
        let blog = Blog::new(
            blog_connection,
            password.as_deref(),
            origin.scheme() == "https",
        );
        drop(password);
        let router = router(blog, origin)?;
        println!("Blog · {public_url} (listening on {local})");
        axum::serve(listener, router)
            .with_graceful_shutdown(shutdown())
            .await
    })
}

async fn shutdown() {
    #[cfg(unix)]
    if let Ok(mut terminate) =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
    {
        tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests;
