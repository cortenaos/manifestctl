use manifestctl::manifest::Project;
use manifestctl::parser::parse_manifest;
use manifestctl::snippets::{create_snippet, include_snippet};
use manifestctl::validation::validate_manifest;
use manifestctl::writer::render_manifest;
use manifestctl::{diff, write_with_backup};

#[test]
fn parser_reads_common_repo_manifest_elements() {
    let manifest = parse_manifest(include_str!("fixtures/default.xml")).unwrap();
    assert_eq!(manifest.remotes.len(), 2);
    assert_eq!(manifest.includes[0].name, "snippets/cortena.xml");
    assert_eq!(manifest.projects[0].clone_depth, Some(1));
}

#[test]
fn validation_reports_duplicate_and_unknown_remote() {
    let mut manifest = parse_manifest(include_str!("fixtures/default.xml")).unwrap();
    manifest.add_project(Project {
        name: String::from("platform/build"),
        path: Some(String::from("build/make")),
        remote: Some(String::from("missing")),
        revision: None,
        groups: None,
        clone_depth: None,
    });
    let errors = validate_manifest(&manifest, std::path::Path::new("tests/fixtures"));
    assert!(
        errors
            .iter()
            .any(|error| error.contains("duplicate project name"))
    );
    assert!(errors.iter().any(|error| error.contains("unknown remote")));
}

#[test]
fn writer_renders_added_project_and_diff() {
    let mut manifest = parse_manifest(include_str!("fixtures/default.xml")).unwrap();
    manifest.add_project(Project {
        name: String::from("platform/frameworks/base"),
        path: Some(String::from("frameworks/base")),
        remote: None,
        revision: None,
        groups: None,
        clone_depth: None,
    });
    let rendered = render_manifest(&manifest).unwrap();
    assert!(diff("", &rendered, "old", "new").contains("frameworks/base"));
}

#[test]
fn snippets_can_be_created_and_included() {
    let temp = tempfile::tempdir().unwrap();
    create_snippet(temp.path(), "snippets/local.xml").unwrap();
    let mut manifest = parse_manifest(include_str!("fixtures/default.xml")).unwrap();
    include_snippet(&mut manifest, "snippets/local.xml");
    assert!(temp.path().join("snippets/local.xml").exists());
    assert!(
        manifest
            .includes
            .iter()
            .any(|include| include.name == "snippets/local.xml")
    );
}

#[test]
fn safe_write_creates_backup_before_replacing_file() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("default.xml");
    std::fs::write(&path, "<manifest/>\n").unwrap();
    let backup = write_with_backup(&path, "<manifest>\n</manifest>\n").unwrap();
    assert!(backup.exists());
}
