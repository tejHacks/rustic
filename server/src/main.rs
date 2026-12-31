//! Rustic: serves the React course and runs the Rust you write in it.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;

mod api;
mod lessons;
mod runner;

const PORT: u16 = 4500;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("server/ sits inside the project");
    let lessons = lessons::load(&root.join("lessons"))?;
    println!("Loaded {} lessons", lessons.len());

    // `rustic --export folder` writes what the hosted site needs instead of a server.
    if let [flag, folder] = &std::env::args().skip(1).collect::<Vec<_>>()[..]
        && flag == "--export"
    {
        export(root, &lessons, Path::new(folder))?;
        return Ok(());
    }

    // 127.0.0.1 only: this server runs code, so it must never face a network.
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
    let listener = tokio::net::TcpListener::bind(address).await.map_err(|e| format!("port {PORT}: {e}"))?;
    println!("Rustic is ready at http://localhost:{PORT}");
    axum::serve(listener, api::router(lessons, root))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

/// Saves the lessons, and the text that Seek searches, as files any web host can serve.
fn export(root: &Path, lessons: &[lessons::Lesson], folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut sources = Vec::new();
    for path in seek::files(&root.join("lessons"), Some("md"))? {
        sources.push((path.strip_prefix(root)?.display().to_string(), std::fs::read_to_string(&path)?));
    }
    std::fs::write(folder.join("lessons.json"), serde_json::to_string(lessons)?)?;
    std::fs::write(folder.join("sources.json"), serde_json::to_string(&sources)?)?;
    println!("Exported {} source files to {}", sources.len(), folder.display());
    Ok(())
}
