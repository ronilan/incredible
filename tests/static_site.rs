// Black-box test for the static_site binary. static_site is a tool-style
// binary (not the app), so it is exercised end-to-end through its executable
// rather than its internals. It regenerates docs/ from the markdown sources.

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

// Serialize runs: the binary writes into docs/, so parallel tests would race.
static RUN_LOCK: Mutex<()> = Mutex::new(());

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run_static_site() {
    let bin = env!("CARGO_BIN_EXE_static_site");
    let status = Command::new(bin)
        .current_dir(manifest_dir())
        .status()
        .expect("failed to run static_site binary");
    assert!(status.success(), "static_site exited unsuccessfully");
}

#[test]
fn builds_pages_and_renders_footnotes_and_autolinks() {
    let _guard = RUN_LOCK.lock().unwrap();
    run_static_site();

    let docs = manifest_dir().join("docs");
    assert!(docs.join("index.html").exists(), "missing docs/index.html");

    let post = docs.join("blog/you-have-two-users.html");
    assert!(post.exists(), "missing generated blog post");
    let html = std::fs::read_to_string(&post).unwrap();

    // Footnote citation renders as an inline link (not superscript).
    assert!(html.contains("class=\"rel fnref\""), "missing footnote ref");
    assert!(html.contains("href=\"#fn-1\""), "missing footnote target");
    // Back-link returns to the citation.
    assert!(
        html.contains("href=\"#fnref-1\""),
        "missing footnote back-link"
    );
    assert!(html.contains("[↩]"), "missing back-link glyph");
    // Bare URLs become external autolinks.
    assert!(html.contains("<a class=\"ext\""), "missing autolink");
}
