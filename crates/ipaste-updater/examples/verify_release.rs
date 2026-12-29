//! Verify the exact application bytes and version before publishing a release.
use ipaste_updater::verify::verify_signed_bytes;
use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::args_os().nth(1).ok_or("expected release directory")?;
    let version = env!("CARGO_PKG_VERSION");
    let public_key = include_str!("../../../key/updater.key.pub");
    for file in [
        format!("PasterToolsForDesktop_{version}_x64-setup.exe"),
        "PasterToolsForDesktop_aarch64.app.tar.gz".into(),
        "PasterToolsForDesktop_x64.app.tar.gz".into(),
    ] {
        let bytes = fs::read(Path::new(&root).join(&file))?;
        let signature = fs::read_to_string(Path::new(&root).join(format!("{file}.sig")))?;
        verify_signed_bytes(public_key, version, &bytes, &signature)?;
        println!("Verified {file} for {version}");
    }
    Ok(())
}
