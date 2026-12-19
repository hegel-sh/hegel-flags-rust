#[test]
fn sdk_dependencies_stay_inside_the_sdk() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    for name in ["hegel-flags", "hegel-flags-eval"] {
        let dir = root.join("rust").join(name);
        let file = dir.join("Cargo.toml");
        for line in std::fs::read_to_string(file).unwrap().lines() {
            if let Some((_, path)) = line.split_once("path = ") {
                let relative = path.split('"').nth(1).unwrap();
                assert!(
                    dir.join(relative)
                        .canonicalize()
                        .unwrap()
                        .starts_with(&root),
                    "{line}"
                );
            }
        }
    }
}
