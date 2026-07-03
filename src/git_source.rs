
use crate::state::{DiffFile, FileStatus};
use git2::Repository;

pub fn list_branches(repo_path: &str) -> Result<Vec<String>, String> {
    let repo = Repository::open(repo_path).map_err(|e| format!("{e}"))?;

    let mut branches = Vec::new();

    for btype in &[git2::BranchType::Local, git2::BranchType::Remote] {
        if let Ok(iter) = repo.branches(Some(*btype)) {
            for item in iter {
                if let Ok((branch, _)) = item {
                    if let Ok(Some(name)) = branch.name() {
                        branches.push(name.to_string());
                    }
                }
            }
        }
    }

    branches.sort();
    branches.dedup();
    Ok(branches)
}

pub fn list_commits(
    repo_path: &str,
    branch: &str,
    max: usize,
) -> Result<Vec<(String, String)>, String> {
    let repo = Repository::open(repo_path).map_err(|e| format!("{e}"))?;

    let obj = repo.revparse_single(branch).map_err(|e| format!("{e}"))?;
    let commit = obj
        .peel_to_commit()
        .map_err(|_| format!("'{branch}' is not a commit"))?;

    let mut rw = repo.revwalk().map_err(|e| format!("{e}"))?;
    rw.push(commit.id()).map_err(|e| format!("{e}"))?;
    rw.set_sorting(git2::Sort::TIME).ok();

    let mut commits = Vec::new();
    for (i, oid_res) in rw.enumerate() {
        if i >= max {
            break;
        }
        let oid = oid_res.map_err(|e| format!("{e}"))?;
        let c = repo.find_commit(oid).map_err(|e| format!("{e}"))?;
        let hash = oid.to_string();
        let short = &hash[..std::cmp::min(8, hash.len())];
        let msg = c.summary().unwrap_or("(no message)");
        commits.push((hash.clone(), format!("{} {}", short, msg)));
    }

    Ok(commits)
}

pub fn diff_files(repo_path: &str, a: &str, b: &str) -> Result<Vec<DiffFile>, String> {
    let repo = Repository::open(repo_path).map_err(|e| format!("{e}"))?;

    let tree_a = repo
        .revparse_single(a)
        .map_err(|e| format!("{e}"))?
        .peel_to_tree()
        .map_err(|_| format!("cannot resolve '{}' to a tree", a))?;
    let tree_b = repo
        .revparse_single(b)
        .map_err(|e| format!("{e}"))?
        .peel_to_tree()
        .map_err(|_| format!("cannot resolve '{}' to a tree", b))?;

    let diff = repo
        .diff_tree_to_tree(Some(&tree_a), Some(&tree_b), None)
        .map_err(|e| format!("{e}"))?;

    let mut files = Vec::new();
    for delta in diff.deltas() {
        let path = delta
            .new_file()
            .path()
            .or_else(|| delta.old_file().path())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let status = match delta.status() {
            git2::Delta::Added => FileStatus::Added,
            git2::Delta::Deleted => FileStatus::Deleted,
            _ => FileStatus::Modified,
        };
        files.push(DiffFile { path, status });
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

pub fn file_content(repo_path: &str, rev: &str, path: &str) -> Result<String, String> {
    let repo = Repository::open(repo_path).map_err(|e| format!("{e}"))?;

    let obj = repo.revparse_single(rev).map_err(|e| format!("{e}"))?;
    let commit = obj
        .peel_to_commit()
        .map_err(|_| format!("'{rev}' is not a commit"))?;
    let tree = commit.tree().map_err(|e| format!("{e}"))?;

    match tree.get_path(std::path::Path::new(path)) {
        Ok(entry) => {
            let blob = repo.find_blob(entry.id()).map_err(|e| format!("{e}"))?;
            let content =
                std::str::from_utf8(blob.content()).map_err(|e| format!("UTF-8 error: {e}"))?;
            Ok(content.to_string())
        }
        Err(_) => Ok(String::new()),
    }
}
