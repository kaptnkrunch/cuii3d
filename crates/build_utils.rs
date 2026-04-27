use std::env;
use std::fs;
use std::path::Path;

pub fn check_layers() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR")
        .map_err(|_| "CARGO_MANIFEST_DIR environment variable not set")?;

    let manifest_path = Path::new(&manifest_dir).join("Cargo.toml");
    let manifest_content = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read Cargo.toml at {:?}: {}", manifest_path, e))?;

    let current_layer = if manifest_content.contains("layer = 0") {
        0
    } else if manifest_content.contains("layer = 1") {
        1
    } else if manifest_content.contains("layer = 2") {
        2
    } else if manifest_content.contains("layer = 3") {
        3
    } else {
        return Err("Every cuii3d crate MUST define [package.metadata.cuii3d] layer in Cargo.toml".into());
    };

    let current_crate_name = manifest_content.lines()
        .find(|l| l.starts_with("name ="))
        .and_then(|l| l.split('=').nth(1))
        .map(|s| s.trim().trim_matches('"'))
        .unwrap_or("unknown");

    for line in manifest_content.lines() {
        let line = line.trim();
        if line.starts_with("cuii3d-") {
            let dep_name = line.split('=').next().unwrap_or("unknown").trim();
            if dep_name == current_crate_name {
                continue;
            }

            let parent_dir = Path::new(&manifest_dir)
                .parent()
                .ok_or_else(|| format!("Could not find parent directory of {}", manifest_dir))?;

            let dep_dir = parent_dir.join(dep_name);

            if let Some(dep_layer) = get_layer(&dep_dir) {
                if dep_layer > current_layer {
                    return Err(format!(
                        "\n\n[LAYER VIOLATION]\nCrate {} (L{}) cannot depend on {} (L{})\nDependencies must flow L3 -> L2 -> L1\n\n",
                        dep_name, current_layer, dep_name, dep_layer
                    ).into());
                }
                if current_layer == 2 && dep_layer == 2 && dep_name != "cuii3d-gateway" {
                    return Err(format!(
                        "\n\n[LAYER VIOLATION]\nL2 systems cannot depend on other L2 systems\nCrate {} (L2) cannot depend on {} (L2)\nUse traits in cuii3d-common instead\n\n",
                        current_crate_name, dep_name
                    ).into());
                }
            }
        }
    }
    Ok(())
}

fn get_layer(path: &Path) -> Option<u32> {
    let toml_path = path.join("Cargo.toml");
    if !toml_path.exists() {
        return None;
    }
    let content = fs::read_to_string(toml_path).ok()?;
    if content.contains("layer = 0") {
        Some(0)
    } else if content.contains("layer = 1") {
        Some(1)
    } else if content.contains("layer = 2") {
        Some(2)
    } else if content.contains("layer = 3") {
        Some(3)
    } else {
        None
    }
}
