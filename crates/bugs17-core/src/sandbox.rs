use crate::error::{CoreError, CoreResult};
use std::path::{Component, Path, PathBuf};

/// Resolves `relative_path` strictly inside `workspace_root`.
///
/// Rejects absolute escapes, `..` traversal, and existing symlinks whose
/// canonical target leaves `workspace_root`.
pub fn resolve_safe_path(workspace_root: &Path, relative_path: &str) -> CoreResult<PathBuf> {
    if relative_path.trim().is_empty() {
        return Err(CoreError::InvalidPath("empty path".to_string()));
    }

    let rel = Path::new(relative_path);
    if rel.is_absolute() {
        return Err(CoreError::PathEscape(relative_path.to_string()));
    }

    for component in rel.components() {
        if matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        ) {
            return Err(CoreError::PathEscape(relative_path.to_string()));
        }
    }

    let canonical_root = workspace_root.canonicalize().map_err(|source| CoreError::Io {
        context: "canonicalize workspace_root",
        source,
    })?;

    let candidate = canonical_root.join(rel);

    // If target already exists, canonicalize it to catch symlink escapes.
    if candidate.exists() {
        let canonical_target = candidate.canonicalize().map_err(|source| CoreError::Io {
            context: "canonicalize target path",
            source,
        })?;
        if !canonical_target.starts_with(&canonical_root) {
            return Err(CoreError::PathEscape(relative_path.to_string()));
        }
        return Ok(canonical_target);
    }

    if !candidate.starts_with(&canonical_root) {
        return Err(CoreError::PathEscape(relative_path.to_string()));
    }

    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("bugs17_test_{label}_{nanos}"));
        let created = fs::create_dir_all(&dir);
        assert!(created.is_ok());
        dir
    }

    #[test]
    fn allows_valid_nested_relative_path() {
        let root = make_temp_dir("allow");
        let res = resolve_safe_path(&root, "src/lib.rs");
        assert!(res.is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn blocks_parent_traversal_and_absolute_paths() {
        let root = make_temp_dir("block");
        assert!(resolve_safe_path(&root, "../../etc/passwd").is_err());
        assert!(resolve_safe_path(&root, "/etc/passwd").is_err());
        assert!(resolve_safe_path(&root, "").is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
