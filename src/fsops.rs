//! File-system helpers with no UI dependency, so they can be unit tested on any host.

use std::{
    fs,
    io,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub const ROOT: &str = "/storage/emulated/0";

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: SystemTime,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Images,
    Videos,
    Audio,
    Documents,
    Apks,
    Any,
}

pub fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

pub fn ext(p: &Path) -> String {
    p.extension().unwrap_or_default().to_string_lossy().to_lowercase()
}

pub fn kind_matches(p: &Path, kind: Kind) -> bool {
    let e = ext(p);
    let e = e.as_str();
    match kind {
        Kind::Images => ["jpg", "jpeg", "png", "gif", "webp", "bmp", "heic"].contains(&e),
        Kind::Videos => ["mp4", "mkv", "mov", "webm", "avi", "3gp"].contains(&e),
        Kind::Audio => ["mp3", "wav", "m4a", "aac", "ogg", "flac"].contains(&e),
        Kind::Documents => {
            ["pdf", "txt", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "csv"].contains(&e)
        }
        Kind::Apks => e == "apk",
        Kind::Any => true,
    }
}

fn make_item(path: PathBuf) -> Option<Item> {
    let md = fs::metadata(&path).ok()?;
    Some(Item {
        name: file_name(&path),
        is_dir: md.is_dir(),
        size: if md.is_dir() { 0 } else { md.len() },
        modified: md.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        path,
    })
}

/// One folder level, folders first, then case-insensitive by name.
pub fn list_dir(dir: &Path) -> Vec<Item> {
    let mut v: Vec<Item> = fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok().and_then(|x| make_item(x.path()))).collect())
        .unwrap_or_default();
    v.sort_by_key(|i| (!i.is_dir, i.name.to_lowercase()));
    v
}

/// Recursively collect files under `root` matching `kind`.
/// Skips hidden folders and Android/ (app-private data), stops at `limit` files,
/// and does not follow symlinked folders.
pub fn scan(root: &Path, kind: Kind, limit: usize) -> Vec<Item> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            if out.len() >= limit {
                return out;
            }
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                if name.starts_with('.') || (dir == root && name == "Android") {
                    continue;
                }
                stack.push(path);
            } else if ft.is_file() && !name.starts_with('.') && kind_matches(&path, kind) {
                if let Some(it) = make_item(path) {
                    out.push(it);
                }
            }
        }
    }
    out
}

/// Newest first.
pub fn sort_newest(v: &mut [Item]) {
    v.sort_by(|a, b| b.modified.cmp(&a.modified));
}

pub fn human_size(bytes: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", v, U[i])
    }
}

/// `dest` if free, otherwise "name (1).ext", "name (2).ext", ...
pub fn unique_dest(dest: &Path) -> PathBuf {
    if !dest.exists() {
        return dest.to_path_buf();
    }
    let stem = dest.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = dest.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let parent = dest.parent().unwrap_or_else(|| Path::new(""));
    (1..)
        .map(|n| parent.join(format!("{} ({}){}", stem, n, ext)))
        .find(|p| !p.exists())
        .unwrap()
}

fn copy_rec(src: &Path, dst: &Path) -> io::Result<()> {
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        for child in fs::read_dir(src)? {
            let child = child?;
            copy_rec(&child.path(), &dst.join(child.file_name()))?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
    }
    Ok(())
}

/// Copy or move `src` into folder `dir`. Never overwrites (picks a unique name) and
/// refuses to paste a folder into itself. Move falls back to copy+delete when
/// rename fails (e.g. across volumes). Returns the final destination.
pub fn paste(src: &Path, dir: &Path, cut: bool) -> io::Result<PathBuf> {
    if src.is_dir() && dir.starts_with(src) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "cannot paste a folder into itself",
        ));
    }
    if cut && src.parent() == Some(dir) {
        return Ok(src.to_path_buf()); // moving into the same folder is a no-op
    }
    let dest = unique_dest(&dir.join(file_name(src)));
    if cut {
        if fs::rename(src, &dest).is_err() {
            copy_rec(src, &dest)?;
            if src.is_dir() {
                fs::remove_dir_all(src)?;
            } else {
                fs::remove_file(src)?;
            }
        }
    } else {
        copy_rec(src, &dest)?;
    }
    Ok(dest)
}

/// Rejects names that would escape the folder or are empty.
pub fn valid_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n != "." && n != ".." && !n.contains('/') && !n.contains('\0')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("myfiles-test-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn sizes() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn scan_is_recursive_and_filtered() {
        let r = tmp("scan");
        fs::create_dir_all(r.join("DCIM/Camera")).unwrap();
        fs::create_dir_all(r.join("Android/data")).unwrap();
        fs::create_dir_all(r.join(".hidden")).unwrap();
        fs::write(r.join("DCIM/Camera/a.JPG"), b"x").unwrap();
        fs::write(r.join("b.png"), b"x").unwrap();
        fs::write(r.join("c.txt"), b"x").unwrap();
        fs::write(r.join("Android/data/skip.png"), b"x").unwrap();
        fs::write(r.join(".hidden/skip.png"), b"x").unwrap();
        let mut names: Vec<_> = scan(&r, Kind::Images, 100).into_iter().map(|i| i.name).collect();
        names.sort();
        assert_eq!(names, vec!["a.JPG", "b.png"]);
        assert_eq!(scan(&r, Kind::Images, 1).len(), 1); // limit respected
        assert_eq!(scan(&r, Kind::Apks, 100).len(), 0);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn list_dir_orders_folders_first() {
        let r = tmp("list");
        fs::create_dir(r.join("zdir")).unwrap();
        fs::write(r.join("a.txt"), b"hello").unwrap();
        let v = list_dir(&r);
        assert_eq!(v[0].name, "zdir");
        assert!(v[0].is_dir);
        assert_eq!(v[1].size, 5);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn paste_never_overwrites() {
        let r = tmp("copy");
        fs::create_dir(r.join("dst")).unwrap();
        fs::write(r.join("f.txt"), b"new").unwrap();
        fs::write(r.join("dst/f.txt"), b"old").unwrap();
        let d = paste(&r.join("f.txt"), &r.join("dst"), false).unwrap();
        assert_eq!(d, r.join("dst/f (1).txt"));
        assert_eq!(fs::read(r.join("dst/f.txt")).unwrap(), b"old");
        assert_eq!(fs::read(&d).unwrap(), b"new");
        assert!(r.join("f.txt").exists());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn paste_folder_into_itself_is_refused() {
        let r = tmp("self");
        fs::create_dir_all(r.join("a/b")).unwrap();
        assert!(paste(&r.join("a"), &r.join("a"), false).is_err());
        assert!(paste(&r.join("a"), &r.join("a/b"), true).is_err());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn cut_moves_and_same_folder_is_noop() {
        let r = tmp("cut");
        fs::create_dir(r.join("dst")).unwrap();
        fs::write(r.join("f.txt"), b"x").unwrap();
        let d = paste(&r.join("f.txt"), &r.join("dst"), true).unwrap();
        assert!(d.exists() && !r.join("f.txt").exists());
        assert_eq!(paste(&d, &r.join("dst"), true).unwrap(), d);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn names() {
        assert!(valid_name("ok name"));
        assert!(!valid_name("  "));
        assert!(!valid_name(".."));
        assert!(!valid_name("a/b"));
    }
}
