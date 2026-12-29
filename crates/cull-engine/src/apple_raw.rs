use crate::{Engine, EngineError, Result};
use cull_types::FileKind;
use parking_lot::Mutex;
use std::collections::VecDeque;
#[cfg(target_os = "macos")]
use std::ffi::{c_char, c_int, CString};
use std::fs;
#[cfg(target_os = "macos")]
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn pelli_render_apple_raw(source: *const c_char, destination: *const c_char) -> c_int;
}

#[cfg(target_os = "macos")]
fn render(input: &Path, output: &Path) -> Result<()> {
    let path = |p: &Path| {
        CString::new(p.as_os_str().as_bytes())
            .map_err(|e| EngineError::io(p, std::io::Error::new(std::io::ErrorKind::InvalidInput, e)))
    };
    let source = path(input)?;
    let destination = path(output)?;
    // SAFETY: the two NUL-terminated paths live for this synchronous call. The native function retains neither pointer and catches ObjC exceptions.
    let status = unsafe { pelli_render_apple_raw(source.as_ptr(), destination.as_ptr()) };
    if status != 1 {
        let reason = match status {
            0 => "unsupported",
            2 => "decode failed",
            3 => "cache write failed",
            _ => "unknown failure",
        };
        log::warn!("Apple RAW preview: {reason}");
        return Err(EngineError::io(input, std::io::Error::other("RAW preview unavailable")));
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn render(input: &Path, output: &Path) -> Result<()> {
    crate::sensor::render(input, output, false)
}

type Entries = VecDeque<(PathBuf, u64)>;

#[derive(Default)]
pub(crate) struct RawCache {
    renderer: Mutex<()>,
    entries: Mutex<Option<Entries>>,
}

impl RawCache {
    pub(crate) fn before_removal(
        &self,
    ) -> (parking_lot::MutexGuard<'_, ()>, parking_lot::MutexGuard<'_, Option<Entries>>) {
        let renderer = self.renderer.lock();
        let mut index = self.entries.lock();
        *index = None;
        (renderer, index)
    }

    fn scan(root: &Path) -> Entries {
        let mut files = Vec::new();
        let Ok(projects) = fs::read_dir(root) else { return Entries::new() };
        for dir in projects.flatten() {
            let project = dir.file_name();
            if project.len() != 16
                || !project.as_bytes().iter().all(u8::is_ascii_hexdigit)
                || !dir.file_type().is_ok_and(|t| t.is_dir())
            {
                continue;
            }
            let Ok(children) = fs::read_dir(dir.path()) else { continue };
            for file in children.flatten() {
                let name = file.file_name();
                let Some((id, suffix)) = name.to_str().and_then(|n| n.split_once('.')) else { continue };
                if id.len() != 40
                    || !id.bytes().all(|b| b.is_ascii_hexdigit())
                    || !(((suffix.starts_with("apple-v1-")
                        || suffix.starts_with("apple-v2-")
                        || suffix.starts_with("flash-v1-"))
                        && suffix.ends_with(".jpg"))
                        || ((suffix.starts_with("sensor-v1-") || suffix.starts_with("sensor-v2-"))
                            && suffix.ends_with(".png")))
                {
                    continue;
                }
                let Ok(meta) = file.metadata() else { continue };
                if !meta.is_file() {
                    continue;
                }
                let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                files.push((modified, file.path(), meta.len()));
            }
        }
        files.sort_unstable_by_key(|f| f.0);
        files.into_iter().map(|(_, path, bytes)| (path, bytes)).collect()
    }

    fn trim(entries: &mut Entries, max_bytes: u64) {
        let mut total: u64 = entries.iter().map(|e| e.1).sum();
        while total > max_bytes {
            let Some((path, size)) = entries.pop_front() else { break };
            total -= size;
            if let Err(e) = fs::remove_file(path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("Could not remove a RAW preview: {}", e.kind());
                }
            }
        }
    }

    fn touch(&self, root: &Path, path: &Path, max_bytes: u64) -> bool {
        let mut index = self.entries.lock();
        let entries = index.get_or_insert_with(|| Self::scan(root));
        let size = fs::symlink_metadata(path).ok().filter(|m| m.is_file()).map_or(0, |m| m.len());
        entries.retain(|(p, _)| p != path);
        if size > 0 {
            // Persist recency across restarts without another database.
            let _ = fs::File::open(path).and_then(|f| f.set_modified(SystemTime::now()));
            entries.push_back((path.to_owned(), size));
        }
        Self::trim(entries, max_bytes);
        size > 0 && size <= max_bytes
    }
}

impl Engine {
    fn raw_budget(&self) -> u64 {
        u64::from(self.settings.read().raw_cache_mb) * 1_000_000
    }

    pub(crate) fn trim_raw_previews(&self) {
        let mut index = self.raw_cache.entries.lock();
        let entries = index.get_or_insert_with(|| RawCache::scan(self.cache_dir()));
        RawCache::trim(entries, self.raw_budget());
    }

    pub(crate) fn clear_raw_previews(&self, project_id: &str) -> Result<()> {
        let _guard = self.raw_cache.renderer.lock();
        let project = self.project_row(project_id)?;
        let dir = self.project_cache_dir(&project.id);
        let mut index = self.raw_cache.entries.lock();
        let entries = index.get_or_insert_with(|| RawCache::scan(self.cache_dir()));
        for (path, _) in entries.iter().filter(|(p, _)| p.parent() == Some(&dir)) {
            if let Err(e) = fs::remove_file(path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    let error = EngineError::io(path, e);
                    *index = None;
                    return Err(error);
                }
            }
        }
        entries.retain(|(p, _)| p.parent() != Some(&dir));
        Ok(())
    }

    pub(crate) fn raw_preview(
        &self,
        project_id: &str,
        photo_id: &str,
        cached_only: bool,
        refresh: bool,
        sensor: bool,
    ) -> Result<String> {
        let _guard = (!cached_only).then(|| self.raw_cache.renderer.lock());
        let state = self.state(project_id)?;
        let source = state
            .lock()
            .assets
            .iter()
            .find(|a| a.id == photo_id && a.primary.kind == FileKind::Raw)
            .map(|a| a.primary.clone())
            .ok_or_else(|| EngineError::PhotoNotFound(photo_id.to_string()))?;

        let dir = self.project_cache_dir(project_id);
        let (kind, ext) = if sensor {
            ("sensor-v2", "png")
        } else if cfg!(target_os = "macos") {
            ("apple-v2", "jpg")
        } else {
            ("flash-v1", "jpg")
        };
        let cached = dir.join(format!("{photo_id}.{kind}-{}-{}.{ext}", source.modified_ms, source.size));
        if refresh && !cached_only {
            match fs::remove_file(&cached) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(EngineError::io(&cached, e)),
            }
        }
        if !self.raw_cache.touch(self.cache_dir(), &cached, self.raw_budget()) {
            if cached_only {
                return Ok(String::new());
            }
            fs::create_dir_all(&dir).map_err(|e| EngineError::io(&dir, e))?;
            if sensor {
                crate::sensor::render(&source.path, &cached, true)?;
            } else {
                render(&source.path, &cached)?;
            }
            if !self.raw_cache.touch(self.cache_dir(), &cached, self.raw_budget()) {
                return Err(EngineError::io(&cached, std::io::Error::other("RAW preview unavailable")));
            }
        }
        Ok(self.url_for(&cached))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a supported local RAW file"]
    fn raw_preview_and_sensor_mask_share_framing() {
        use crate::testing::{test_engine, Recorder};
        let tmp = tempfile::tempdir().unwrap();
        let engine = test_engine(tmp.path(), std::sync::Arc::new(Recorder::default()));
        let dir = tmp.path().join("photos");
        fs::create_dir(&dir).unwrap();
        let src = PathBuf::from(std::env::var_os("PELLI_R6").unwrap());
        fs::copy(&src, dir.join(src.file_name().unwrap())).unwrap();
        let project = engine.open_folder(&dir, false).unwrap().id;
        let id = engine.state(&project).unwrap().lock().assets[0].id.clone();
        let mut ratios = Vec::new();
        for sensor in [false, true] {
            let start = std::time::Instant::now();
            let url = engine.raw_preview(&project, &id, false, false, sensor).unwrap();
            let first = start.elapsed();
            let hit = std::time::Instant::now();
            assert_eq!(engine.raw_preview(&project, &id, true, false, sensor).unwrap(), url);
            println!("sensor={sensor} first={first:?} cached={:?}", hit.elapsed());
            let file = fs::read_dir(engine.project_cache_dir(&project))
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|p| engine.url_for(p) == url)
                .unwrap();
            let (w, h) = image::image_dimensions(file).unwrap();
            println!("size {w}x{h}");
            ratios.push(w as f64 / h as f64);
        }
        assert!((ratios[0] / ratios[1] - 1.).abs() < 0.01);
    }

    #[test]
    fn missing_raw_does_not_leave_a_cache_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("preview.jpg");
        assert!(render(&tmp.path().join("missing.CR3"), &out).is_err());
        assert!(!out.exists());
    }

    fn preview(dir: &Path, number: usize) -> PathBuf {
        fs::create_dir_all(dir).unwrap();
        let path = dir.join(format!("{number:040x}.apple-v2-1-1.jpg"));
        fs::write(&path, [1; 4]).unwrap();
        path
    }

    #[test]
    fn least_recently_used_files_go_first_across_projects() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("1111111111111111");
        let b = tmp.path().join("2222222222222222");
        let first = preview(&a, 1);
        let second = preview(&b, 2);
        let third = preview(&a, 3);
        let cache = RawCache::default();
        for file in [&first, &second, &third, &first] {
            assert!(cache.touch(tmp.path(), file, 12));
        }
        let mut index = cache.entries.lock();
        let entries = index.as_mut().unwrap();
        assert_eq!(entries.len(), 3);
        RawCache::trim(entries, 8);
        assert!(!second.exists());
        assert!(first.exists() && third.exists());
        RawCache::trim(entries, 4);
        assert!(first.exists() && !third.exists());
    }

    #[test]
    fn cached_only_never_renders_and_export_cleanup_is_project_scoped() {
        use crate::testing::{test_engine, Recorder};
        let tmp = tempfile::tempdir().unwrap();
        let engine = test_engine(tmp.path(), std::sync::Arc::new(Recorder::default()));
        let photos = tmp.path().join("photos");
        fs::create_dir(&photos).unwrap();
        let original = photos.join("test.CR3");
        fs::write(&original, b"not decodable").unwrap();
        let project = engine.open_folder(&photos, false).unwrap().id;
        let asset = engine.state(&project).unwrap().lock().assets[0].clone();
        let dir = engine.project_cache_dir(&project);
        let other = preview(&engine.cache_dir().join("1234567890abcdef"), 1);
        let old = preview(&dir, 2);
        let thumb = dir.join(format!("{}.t.jpg", asset.id));
        let camera = dir.join(format!("{}.f.jpg", asset.id));
        for path in [&thumb, &camera] {
            fs::write(path, b"preserve").unwrap();
        }
        assert_eq!(engine.raw_preview(&project, &asset.id, true, false, false).unwrap(), "");
        let cached = dir.join(format!(
            "{}.{}-{}-{}.jpg",
            asset.id,
            if cfg!(target_os = "macos") { "apple-v2" } else { "flash-v1" },
            asset.primary.modified_ms,
            asset.primary.size
        ));
        fs::write(&cached, b"cached").unwrap();
        assert_eq!(engine.raw_preview(&project, &asset.id, true, false, true).unwrap(), "");
        let mask = dir.join(format!("{}.sensor-v2-{}-{}.png", asset.id, asset.primary.modified_ms, asset.primary.size));
        fs::write(&mask, b"mask").unwrap();
        assert_eq!(engine.raw_preview(&project, &asset.id, true, false, true).unwrap(), engine.url_for(&mask));
        let url = engine.raw_preview(&project, &asset.id, true, false, false).unwrap();
        assert_eq!(url, engine.url_for(&cached));
        assert_eq!(engine.raw_preview(&project, &asset.id, false, false, false).unwrap(), url);
        engine.clear_raw_previews(&project).unwrap();
        assert!(!cached.exists() && !old.exists() && !mask.exists());
        assert!(thumb.exists() && camera.exists() && original.exists() && other.exists());
        assert_eq!(engine.raw_preview(&project, &asset.id, true, false, false).unwrap(), "");
    }

    #[test]
    fn a_smaller_budget_is_applied_immediately_and_survives_restart() {
        use crate::testing::{test_engine, Recorder};
        let tmp = tempfile::tempdir().unwrap();
        let open = || test_engine(tmp.path(), std::sync::Arc::new(Recorder::default()));
        let engine = open();
        let dir = engine.cache_dir().join("1111111111111111");
        let a = preview(&dir, 1);
        let b = preview(&dir, 2);
        for file in [&a, &b] {
            fs::OpenOptions::new().write(true).open(file).unwrap().set_len(60_000_000).unwrap();
            assert!(engine.raw_cache.touch(engine.cache_dir(), file, engine.raw_budget()));
        }
        engine.set_settings(serde_json::from_str(r#"{"rawCacheMb":100}"#).unwrap()).unwrap();
        assert!(!a.exists() && b.exists());
        drop(engine);
        assert_eq!(open().raw_budget(), 100_000_000);
    }
}
