//! Portable project bundles (`library_export`, `library_import_zip`): the
//! live setup and the local files it names, in one zip with `manifest.json`
//! and `assets/`. Importing restores the files under the library's
//! `bundles` folder, rewrites their paths in the setup and adds it as a new
//! collection and profile.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use litscast_protocol::api::RpcError;
use litscast_protocol::library::{
    LibraryBundleAsset, LibraryExport, LibraryExportParams, LibraryImportParams,
    LibraryImportZipParams, LibraryZipImported,
};
use litscast_protocol::Setup;
use serde_json::{Value, json};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::Daemon;
use crate::roots::Access;

const MAX_MANIFEST: u64 = 16 * 1024 * 1024;
const MAX_TOTAL: u64 = 8 * 1024 * 1024 * 1024;
const MAX_FILES: usize = 4096;

const MEDIA_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "ico", "mp4", "mov", "m4v", "mkv", "webm",
    "avi", "mp3", "wav", "m4a", "aac", "ogg", "flac", "opus", "cube", "wgsl", "html", "htm",
];

fn invalid(message: impl Into<String>) -> RpcError {
    RpcError {
        code: RpcError::INVALID_PARAMS,
        message: message.into(),
    }
}

fn failed(message: impl Into<String>) -> RpcError {
    RpcError {
        code: RpcError::FAILED,
        message: message.into(),
    }
}

fn expand_home(text: &str) -> PathBuf {
    if let Some(rest) = text.strip_prefix("~/").or_else(|| text.strip_prefix("~\\")) {
        if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(text)
}

fn looks_like_asset(text: &str) -> bool {
    if text.trim().is_empty() || text.contains("://") || text.contains('\n') {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    let Some(ext) = lower.rsplit_once('.').map(|(_, ext)| ext) else {
        return false;
    };
    if !MEDIA_EXTENSIONS.contains(&ext) {
        return false;
    }
    // Plain names like "logo.png" are text or ids; only paths are files.
    Path::new(text).is_absolute() || text.contains('/') || text.contains('\\')
}

fn collect_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_strings(item, out);
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                collect_strings(item, out);
            }
        }
        _ => {}
    }
}

fn rewrite_strings(value: &mut Value, map: &BTreeMap<String, String>) {
    match value {
        Value::String(text) => {
            if let Some(new) = map.get(text.as_str()) {
                *text = new.clone();
            }
        }
        Value::Array(items) => {
            for item in items {
                rewrite_strings(item, map);
            }
        }
        Value::Object(fields) => {
            for item in fields.values_mut() {
                rewrite_strings(item, map);
            }
        }
        _ => {}
    }
}

fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == ' ');
    if cleaned.is_empty() {
        "asset".into()
    } else {
        cleaned.to_string()
    }
}

impl Daemon {
    pub(crate) fn library_export(
        &self,
        params: LibraryExportParams,
    ) -> Result<LibraryExport, RpcError> {
        let path = self.checked_path(
            "path",
            &params.path.to_string_lossy(),
            Access::Write,
        )?;
        let setup = {
            let state = self.state.read();
            state
                .setup
                .clone()
                .ok_or_else(|| RpcError {
                    code: RpcError::WRONG_STATE,
                    message: "library_export: there is no live setup to export".into(),
                })?
        };
        let name = params
            .name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| setup.name.clone());
        let setup_value = serde_json::to_value(&setup).map_err(|e| failed(e.to_string()))?;
        let mut strings = Vec::new();
        collect_strings(&setup_value, &mut strings);
        let mut assets: Vec<(LibraryBundleAsset, String)> = Vec::new();
        let mut missing: Vec<String> = Vec::new();
        let mut seen = HashSet::new();
        for text in strings {
            if !seen.insert(text.clone()) {
                continue;
            }
            let disk = expand_home(&text);
            if disk.is_file() && assets.len() < MAX_FILES {
                let index = assets.len();
                let stem = disk
                    .file_name()
                    .map(|n| safe_file_name(&n.to_string_lossy()))
                    .unwrap_or_else(|| "asset".into());
                let entry = format!("assets/{index}-{stem}");
                assets.push((
                    LibraryBundleAsset {
                        path: disk,
                        entry,
                    },
                    text,
                ));
            } else if !disk.exists() && looks_like_asset(&text) && !missing.contains(&text) {
                missing.push(text);
            }
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)
                .map_err(|e| failed(format!("path: could not make {}: {e}", parent.display())))?;
        }
        let file = File::create(&path)
            .map_err(|e| failed(format!("path: could not create {}: {e}", path.display())))?;
        let mut archive = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let manifest = json!({
            "format": "litscast-bundle",
            "version": 1,
            "created_at": chrono::Local::now().to_rfc3339(),
            "name": name,
            "setup": setup_value,
            "assets": assets.iter().map(|(asset, original)| json!({
                "original": original,
                "entry": asset.entry,
            })).collect::<Vec<_>>(),
            "missing": missing,
        });
        let write_zip = |archive: &mut ZipWriter<File>| -> Result<(), RpcError> {
            archive
                .start_file("manifest.json", options)
                .map_err(|e| failed(e.to_string()))?;
            archive
                .write_all(manifest.to_string().as_bytes())
                .map_err(|e| failed(e.to_string()))?;
            for (asset, _) in &assets {
                let mut source = File::open(&asset.path).map_err(|e| {
                    failed(format!(
                        "asset {}: could not read: {e}",
                        asset.path.display()
                    ))
                })?;
                archive
                    .start_file(asset.entry.clone(), options)
                    .map_err(|e| failed(e.to_string()))?;
                std::io::copy(&mut source, archive).map_err(|e| failed(e.to_string()))?;
            }
            Ok(())
        };
        if let Err(error) = write_zip(&mut archive) {
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        let file = archive.finish().map_err(|e| failed(e.to_string()))?;
        drop(file);
        let bytes = std::fs::metadata(&path)
            .map_err(|e| failed(e.to_string()))?
            .len();
        Ok(LibraryExport {
            path,
            name,
            assets: assets.into_iter().map(|(asset, _)| asset).collect(),
            missing,
            bytes,
        })
    }

    pub(crate) fn library_import_zip(
        &self,
        params: LibraryImportZipParams,
    ) -> Result<LibraryZipImported, RpcError> {
        let path = self.checked_path("path", &params.path.to_string_lossy(), Access::Read)?;
        let file = File::open(&path)
            .map_err(|e| invalid(format!("path: could not open {}: {e}", path.display())))?;
        let mut archive = ZipArchive::new(file)
            .map_err(|e| invalid(format!("path: not a zip file: {e}")))?;
        let manifest: Value = {
            let entry = archive
                .by_name("manifest.json")
                .map_err(|_| invalid("path: not a Litscast bundle: manifest.json is missing"))?;
            if entry.size() > MAX_MANIFEST {
                return Err(invalid("path: manifest.json is too large"));
            }
            let mut text = String::new();
            entry
                .take(MAX_MANIFEST)
                .read_to_string(&mut text)
                .map_err(|e| invalid(format!("path: could not read manifest.json: {e}")))?;
            serde_json::from_str(&text)
                .map_err(|e| invalid(format!("path: manifest.json is not valid JSON: {e}")))?
        };
        if manifest["format"] != "litscast-bundle" || manifest["version"] != 1 {
            return Err(invalid(
                "path: not a Litscast bundle (wrong format or version)",
            ));
        }
        let mut setup_value = manifest["setup"].clone();
        let bundle_name = manifest["name"]
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("Bundle");
        let base = self.state.read().file.root().join("bundles");
        let stamp = format!(
            "{}-{}",
            chrono::Local::now().format("%Y%m%d-%H%M%S"),
            std::process::id()
        );
        let folder = base.join(format!("{}-{stamp}", safe_file_name(bundle_name)));
        std::fs::create_dir_all(&folder)
            .map_err(|e| failed(format!("could not make {}: {e}", folder.display())))?;

        let mut entries: Vec<(String, String)> = Vec::new();
        if let Some(list) = manifest["assets"].as_array() {
            for item in list {
                if let (Some(original), Some(entry)) = (
                    item["original"].as_str(),
                    item["entry"].as_str(),
                ) {
                    entries.push((original.to_string(), entry.to_string()));
                }
            }
        }
        let mut extracted: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut total = 0u64;
        let extract = |archive: &mut ZipArchive<File>,
                       folder: &Path,
                       extracted: &mut BTreeMap<String, PathBuf>,
                       total: &mut u64|
         -> Result<(), RpcError> {
            let names: Vec<String> = archive
                .file_names()
                .filter_map(|name| name.ok().map(|name| name.into_owned()))
                .collect();
            for name in names {
                if name == "manifest.json" {
                    continue;
                }
                if name.ends_with('/') {
                    continue;
                }
                let file_entry = archive
                    .by_name(&name)
                    .map_err(|e| invalid(format!("entry {name:?}: {e}")))?;
                let relative = Path::new(&name)
                    .components()
                    .filter_map(|component| match component {
                        std::path::Component::Normal(part) => Some(part),
                        _ => None,
                    })
                    .collect::<PathBuf>();
                if relative.as_os_str().is_empty() || relative != Path::new(&name) {
                    return Err(invalid(format!("unsafe entry path {name:?}")));
                }
                *total = total
                    .checked_add(file_entry.size())
                    .filter(|total| *total <= MAX_TOTAL)
                    .ok_or_else(|| invalid("bundle is too large to extract"))?;
                let destination = folder.join(&relative);
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| failed(e.to_string()))?;
                }
                let mut out = File::create(&destination).map_err(|e| {
                    failed(format!("could not write {}: {e}", destination.display()))
                })?;
                std::io::copy(&mut file_entry.take(MAX_TOTAL), &mut out)
                    .map_err(|e| failed(e.to_string()))?;
                extracted.insert(name, destination);
            }
            Ok(())
        };
        if let Err(error) = extract(&mut archive, &folder, &mut extracted, &mut total) {
            let _ = std::fs::remove_dir_all(&folder);
            return Err(error);
        }
        let mut replace = BTreeMap::new();
        let mut assets = Vec::new();
        let mut missing = Vec::new();
        for (original, entry) in entries {
            if let Some(destination) = extracted.get(&entry) {
                replace.insert(original, destination.to_string_lossy().into_owned());
                assets.push(LibraryBundleAsset {
                    path: destination.clone(),
                    entry,
                });
            } else {
                missing.push(original);
            }
        }
        rewrite_strings(&mut setup_value, &replace);
        let setup: Setup = serde_json::from_value(setup_value).map_err(|e| {
            let _ = std::fs::remove_dir_all(&folder);
            invalid(format!("setup: {e}"))
        })?;
        let change = match self.library_import(LibraryImportParams {
            setup: Some(setup),
            collection: None,
            profile: None,
            name: params.name.or_else(|| Some(bundle_name.to_string())),
            switch: params.switch,
        }) {
            Ok(change) => change,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&folder);
                return Err(error);
            }
        };
        Ok(LibraryZipImported {
            change,
            folder,
            assets,
            missing,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use litscast_protocol::SourceKind;
    use litscast_protocol::library::{Collection, LibraryKind};

    #[test]
    fn export_packs_local_files_and_reports_missing_ones() {
        let dir = std::env::temp_dir().join(format!("litscast-bundle-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let image = dir.join("logo.png");
        std::fs::write(&image, [1u8, 2, 3, 4]).unwrap();
        let missing = dir.join("missing.png");
        let setup: Setup = serde_json::from_value(json!({
            "version": 1,
            "name": "Bundle Test",
            "canvas": {"width": 1280, "height": 720, "fps": 30},
            "sources": [
                {"id": "logo", "name": "Logo", "kind": "image", "path": image.to_string_lossy()},
                {"id": "gone", "name": "Gone", "kind": "image", "path": missing.to_string_lossy()},
            ],
            "scenes": [{"id": "main", "name": "Main", "items": [{"source": "logo", "rect": {"x":0,"y":0,"width":640,"height":360}}]}],
            "recording": {
                "folder": dir.to_string_lossy(),
                "program": {"enabled": true, "encoder": {"codec": "hevc"}},
            },
        }))
        .unwrap();
        let daemon = Daemon::default();
        daemon.state.lock().setup = Some(setup);
        let out = dir.join("bundle.zip");
        let exported = daemon
            .library_export(LibraryExportParams {
                path: out.clone(),
                name: None,
            })
            .unwrap();
        assert_eq!(exported.name, "Bundle Test");
        assert_eq!(exported.assets.len(), 1);
        assert_eq!(exported.missing, vec![missing.to_string_lossy().to_string()]);
        let file = File::open(&out).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let manifest: Value = {
            let mut text = String::new();
            archive
                .by_name("manifest.json")
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            serde_json::from_str(&text).unwrap()
        };
        assert_eq!(manifest["format"], "litscast-bundle");
        assert_eq!(manifest["setup"]["name"], "Bundle Test");
        assert_eq!(manifest["assets"][0]["original"], image.to_string_lossy().as_ref());
        let mut bytes = Vec::new();
        archive
            .by_name(manifest["assets"][0]["entry"].as_str().unwrap())
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        assert_eq!(bytes, [1u8, 2, 3, 4]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_zip_extracts_media_rewrites_its_path_and_reports_missing_assets() {
        let root = std::env::temp_dir().join(format!(
            "litscast-bundle-import-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let original_logo = "C:/from-another-pc/logo.png";
        let original_gone = "C:/from-another-pc/gone.png";
        let zip_path = root.join("bundle.zip");
        let media = [9u8, 8, 7, 6];
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            let setup = json!({
                "version": 1,
                "name": "Portable Import",
                "canvas": {"width": 1280, "height": 720, "fps": 30},
                "sources": [
                    {"id": "logo", "name": "Logo", "kind": "image", "path": original_logo},
                    {"id": "gone", "name": "Gone", "kind": "image", "path": original_gone},
                ],
                "scenes": [{
                    "id": "main", "name": "Main",
                    "items": [{"source": "logo", "rect": {"x":0,"y":0,"width":640,"height":360}}],
                }],
                "recording": {
                    "folder": root.to_string_lossy(),
                    "program": {"enabled": true, "encoder": {"codec": "hevc"}},
                },
            });
            let manifest = json!({
                "format": "litscast-bundle",
                "version": 1,
                "name": "Portable Import",
                "setup": setup,
                "assets": [
                    {"original": original_logo, "entry": "assets/0-logo.png"},
                    {"original": original_gone, "entry": "assets/1-gone.png"},
                ],
            });
            writer.start_file("manifest.json", options).unwrap();
            writer
                .write_all(manifest.to_string().as_bytes())
                .unwrap();
            writer.start_file("assets/0-logo.png", options).unwrap();
            writer.write_all(&media).unwrap();
            writer.finish().unwrap();
        }
        let daemon = Daemon::default();
        let library = root.join("library");
        let library_root = library.join("setup");
        daemon.state.lock().file = crate::store::Store::new(library.join("setup.toml"));
        let imported = daemon
            .library_import_zip(LibraryImportZipParams {
                path: zip_path,
                name: None,
                switch: false,
            })
            .unwrap();
        assert!(imported.folder.starts_with(library_root.join("bundles")));
        assert_eq!(imported.assets.len(), 1);
        assert_eq!(imported.assets[0].entry, "assets/0-logo.png");
        let extracted = &imported.assets[0].path;
        assert!(extracted.is_file());
        assert_eq!(std::fs::read(extracted).unwrap(), media);
        assert_eq!(imported.missing, vec![original_gone.to_string()]);
        let id = imported.change.collection.as_ref().unwrap().id.clone();
        let collection_path =
            crate::store::document_path(&library_root, LibraryKind::Collection, &id);
        let collection: Collection = crate::store::read_document(&collection_path).unwrap();
        let logo = collection.sources.iter().find(|s| s.id == "logo").unwrap();
        let SourceKind::Image(image) = &logo.kind else {
            panic!("logo should be an image");
        };
        assert_eq!(Path::new(&image.path), extracted.as_path());
        let gone = collection.sources.iter().find(|s| s.id == "gone").unwrap();
        let SourceKind::Image(image) = &gone.kind else {
            panic!("gone should be an image");
        };
        assert_eq!(image.path, original_gone);
        let _ = std::fs::remove_dir_all(&root);
    }
}
