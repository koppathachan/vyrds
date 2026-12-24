use std::fs;
use std::path::Path;

const FORBIDDEN: [&str; 7] = [
    "std::fs",
    "std::io",
    "std::net",
    "std::time",
    "tokio",
    "std::env",
    "std::process",
];

#[test]
fn the_sources_module_reads_no_file() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sources");
    let mut scanned = 0;
    for entry in fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        let source = fs::read_to_string(&path).unwrap();
        for module in FORBIDDEN {
            assert!(
                !source.contains(module),
                "{} names {module}",
                path.display()
            );
        }
        scanned += 1;
    }
    assert!(scanned > 1, "the source files were not found");
}
