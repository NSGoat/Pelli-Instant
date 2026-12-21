//! On-demand colour previews, isolated from camera previews and analysis.
use crate::{Engine, EngineError, Result};
use cull_types::FileKind;
use std::ffi::{c_char, c_int, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

unsafe extern "C" {
    fn pelli_render_apple_raw(source: *const c_char, destination: *const c_char) -> c_int;
}

fn render(input: &Path, output: &Path) -> Result<()> {
    let path = |p: &Path| {
        CString::new(p.as_os_str().as_bytes())
            .map_err(|e| EngineError::io(p, std::io::Error::new(std::io::ErrorKind::InvalidInput, e)))
    };
    let source = path(input)?;
    let destination = path(output)?;
    // SAFETY: the two NUL-terminated paths live for this synchronous call.
    // The native function retains neither pointer and catches ObjC exceptions.
    if unsafe { pelli_render_apple_raw(source.as_ptr(), destination.as_ptr()) } == 0 {
        return Err(EngineError::io(input, std::io::Error::other("Apple RAW preview unavailable")));
    }
    Ok(())
}

impl Engine {
    pub(crate) fn apple_raw_preview(&self, project_id: &str, photo_id: &str) -> Result<String> {
        // Resolve the file from the project. Never accept a path from the webview.
        let state = self.state(project_id)?;
        let source = state
            .lock()
            .assets
            .iter()
            .find(|a| a.id == photo_id && a.primary.kind == FileKind::Raw)
            .map(|a| a.primary.clone())
            .ok_or_else(|| EngineError::PhotoNotFound(photo_id.to_string()))?;

        // Never hold the project lock during a render. Keep peak RAW memory
        // bounded even when another window requests the same image.
        static RENDER: parking_lot::Mutex<()> = parking_lot::Mutex::new(());
        let _guard = RENDER.lock();
        let dir = self.project_cache_dir(project_id);
        let cached = dir.join(format!("{photo_id}.apple-v1-{}-{}.jpg", source.modified_ms, source.size));
        if !cached.is_file() {
            std::fs::create_dir_all(&dir).map_err(|e| EngineError::io(&dir, e))?;
            render(&source.path, &cached)?;
        }
        Ok(self.url_for(&cached))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_raw_does_not_leave_a_cache_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("preview.jpg");
        assert!(render(&tmp.path().join("missing.CR3"), &out).is_err());
        assert!(!out.exists());
    }
}
