//! Guards against authored JSON keys that Serde would otherwise silently ignore.

/// Every struct that content is authored into must reject a key it does not
/// read. Scanning the source is the only way to ask this: derive attributes
/// are gone by runtime, and there is nothing to reflect over.
///
/// The exceptions are deliberate and narrow. **Save-side structs stay
/// lenient**, because they parse files written by *older builds* rather
/// than files written by hand — `HabitatStateEntry.placed_day` was deleted
/// as dead in an earlier pass, and a save from before that still carries
/// it. Strictness is right for content an author controls and wrong for a
/// record the player already has on disk.
#[test]
fn every_content_schema_rejects_a_key_it_does_not_read() {
    /// Whole files that parse what *older builds wrote*, not what an author
    /// typed. `HabitatStateEntry.placed_day` was deleted as dead in an
    /// earlier pass, and every save from before that still carries it.
    const SAVE_SIDE_FILES: [&str; 3] = [
        "src/data/save_models.rs",
        "src/data/save_memory_models.rs",
        "src/data/schema_progression.rs",
    ];
    /// Read from both sides: the journal's own beat record is content in
    /// `narrative_text.json` and state in a save file.
    const SAVE_SIDE_STRUCTS: [&str; 1] = ["JournalMilestoneEntry"];

    let crate_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut lenient = Vec::new();
    let mut checked = 0usize;
    for path in rust_sources(crate_root) {
        if SAVE_SIDE_FILES.contains(&path.as_str()) {
            continue;
        }
        let source = std::fs::read_to_string(crate_root.join(&path))
            .unwrap_or_else(|error| panic!("{path} should be readable: {error}"));
        let lines = source.lines().collect::<Vec<_>>();
        for (index, line) in lines.iter().enumerate() {
            let Some(name) = struct_name(line) else {
                continue;
            };
            if SAVE_SIDE_STRUCTS.contains(&name) {
                continue;
            }
            // The attributes and doc comment immediately above the
            // declaration, read upwards until something else starts.
            let attributes = lines[..index]
                .iter()
                .rev()
                .take_while(|earlier| {
                    let earlier = earlier.trim();
                    earlier.starts_with("#[") || earlier.starts_with("///")
                })
                .collect::<Vec<_>>();
            // Only structs content is actually parsed into. A plain runtime
            // struct has nothing to be strict about.
            if !attributes.iter().any(|line| line.contains("Deserialize")) {
                continue;
            }
            checked += 1;
            if !attributes
                .iter()
                .any(|line| line.contains("deny_unknown_fields"))
            {
                lenient.push(format!("{name} in {path}"));
            }
        }
    }

    lenient.sort();
    // A source-scanning guard fails open: rename a file or change how a
    // struct is declared and it quietly checks nothing while still passing.
    // There were forty-odd content structs when this was written.
    assert!(
        checked >= 35,
        "the sweep only found {checked} content structs, so it is not looking where it thinks"
    );
    assert!(
        lenient.is_empty(),
        "content schemas that would silently swallow a key nobody reads:
{lenient:#?}"
    );
}

/// Every `.rs` file under `src`, so the sweep cannot miss a schema by
/// living somewhere nobody thought of. The struct that started all this —
/// `UiArtCatalog` — is in `src/art`, not in `src/data`, and a hand-written
/// list of "the schema files" would have skipped exactly it.
fn rust_sources(crate_root: &std::path::Path) -> Vec<String> {
    fn walk(crate_root: &std::path::Path, directory: &std::path::Path, found: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(crate_root, &path, found);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                found.push(
                    path.strip_prefix(crate_root)
                        .expect("source is in crate")
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut found = Vec::new();
    walk(crate_root, &crate_root.join("src"), &mut found);
    found.sort();
    found
}

/// The name on a `struct Foo {` line, ignoring visibility.
fn struct_name(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line
        .strip_prefix("pub(crate) struct ")
        .or_else(|| line.strip_prefix("pub(super) struct "))
        .or_else(|| line.strip_prefix("struct "))?;
    let name = rest
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()?;
    (!name.is_empty()).then_some(name)
}
