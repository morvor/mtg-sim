//! `docs/CI.md` carries a verbatim copy of every GitHub Actions workflow in
//! `.github/workflows/` (so they can be added by hand where pushing workflow files is
//! refused). The files are canonical: when one changes, copy it into docs/CI.md.

use std::path::PathBuf;

#[test]
fn docs_ci_md_has_every_workflow_verbatim() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let doc = std::fs::read_to_string(root.join("docs/CI.md")).expect("docs/CI.md");
    let Ok(dir) = std::fs::read_dir(root.join(".github/workflows")) else {
        // A checkout without the workflow files: docs/CI.md is all there is.
        return;
    };
    let mut n = 0;
    for e in dir {
        let path = e.unwrap().path();
        if !path.extension().is_some_and(|x| x == "yml" || x == "yaml") {
            continue;
        }
        n += 1;
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        let block = format!("```yaml\n{text}```");
        assert!(
            doc.contains(&format!("`.github/workflows/{name}`")) && doc.contains(&block),
            "docs/CI.md must contain .github/workflows/{name} verbatim, in a ```yaml block \
             after a line naming it: copy the file into docs/CI.md"
        );
    }
    assert!(n > 0, "no workflow files in .github/workflows");
}
