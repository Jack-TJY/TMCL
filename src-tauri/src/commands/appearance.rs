//! `appearance_*` 命令：自定义背景图片与外观方案（`.tmcltheme`）导入导出（PLAN.md M1-19、M3-05）。
//!
//! 图片复制到 `<data_root>/ui/backgrounds/`，文件名由启动器生成；`config.json` 的
//! `appearance.background.image` 只保存文件名，界面经 `appearance_read_background`
//! 取回图片内容，不直接访问文件系统。

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, ErrorKind, Read, Seek, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Response;
use tmcl_common::config::{AppearanceConfig, BackgroundConfig, BackgroundKind, ThemeMode};
use tmcl_common::{AppError, AppResult, Config, DataPaths, ErrorCode, write_atomic};
use ts_rs::TS;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::commands::layout::{self, WidgetPlacement};
use crate::commands::settings::{LauncherSettings, accent_valid};
use crate::state::AppState;

/// 背景图片的大小上限（字节）。
pub const MAX_IMAGE_BYTES: u64 = 32 * 1024 * 1024;
/// 背景模糊半径上限（px）。
pub const MAX_BLUR: u8 = 40;
/// 外观方案 `theme.json` 的当前结构版本。
pub const THEME_SCHEMA: u64 = 1;

const THEME_MANIFEST: &str = "theme.json";
const MAX_THEME_JSON_BYTES: u64 = 1024 * 1024;
const MAX_THEME_ARCHIVE_BYTES: u64 = MAX_IMAGE_BYTES + MAX_THEME_JSON_BYTES;
const MAX_THEME_ENTRIES: usize = 16;

/// `appearance_export_theme` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct AppearanceExportThemeArgs {
    /// 目标 `.tmcltheme` 文件的绝对路径，已存在时覆盖。
    pub dest: String,
}

/// `appearance_import_theme` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct AppearanceImportThemeArgs {
    /// `.tmcltheme` 文件的绝对路径。
    pub path: String,
}

/// `appearance_import_theme` 的返回值。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct AppearanceThemeImported {
    /// 导入后最新的启动器设置（`theme` 与 `appearance` 已更新）。
    pub settings: LauncherSettings,
    /// 包内是否包含主页布局并已写入 `ui/layout.json`。
    pub layout_updated: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct ThemeManifest {
    schema: u64,
    theme: ThemeMode,
    appearance: AppearanceConfig,
    #[serde(default)]
    widgets: Option<Vec<WidgetPlacement>>,
}

/// `appearance_import_background` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct AppearanceImportArgs {
    /// 用户选中的图片的绝对路径。
    pub path: String,
}

/// `appearance_import_background` 的返回值。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct AppearanceImported {
    /// 复制后的文件名，写入 `appearance.background.image`。
    pub image: String,
}

/// `appearance_read_background` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct AppearanceImageArgs {
    /// `appearance.background.image` 中的文件名。
    pub image: String,
}

/// 把当前主题、外观设置（含自定义背景图片）与主页布局导出为 `.tmcltheme`。
#[tauri::command]
pub async fn appearance_export_theme(
    state: State<'_, AppState>,
    args: AppearanceExportThemeArgs,
) -> Result<(), AppError> {
    let dest = Path::new(&args.dest);
    if !dest.is_absolute() {
        return Err(AppError::new(ErrorCode::CommonInternal)
            .with_param("dest", dest.display())
            .with_detail("appearance_export_theme: dest must be an absolute path"));
    }
    let paths = state.data()?;
    let _guard = state.config_lock.lock().await;
    export_theme(paths, dest)
}

/// 把图片复制到背景目录，返回新文件名；同时清理除新图片和当前设置所用图片之外的旧图片。
#[tauri::command]
pub async fn appearance_import_background(
    state: State<'_, AppState>,
    args: AppearanceImportArgs,
) -> Result<AppearanceImported, AppError> {
    let paths = state.data()?;
    let _guard = state.config_lock.lock().await;
    import_background(paths, Path::new(&args.path))
}

/// 从 `.tmcltheme` 导入外观方案并写入设置与主页布局。
#[tauri::command]
pub async fn appearance_import_theme(
    state: State<'_, AppState>,
    args: AppearanceImportThemeArgs,
) -> Result<AppearanceThemeImported, AppError> {
    let source = Path::new(&args.path);
    if !source.is_absolute() {
        return Err(AppError::new(ErrorCode::CommonInternal)
            .with_param("path", source.display())
            .with_detail("appearance_import_theme: path must be an absolute path"));
    }
    let paths = state.data()?;
    let _guard = state.config_lock.lock().await;
    import_theme(paths, source)
}

/// 读取背景图片，以二进制返回（前端收到 `ArrayBuffer`）。
#[tauri::command]
pub async fn appearance_read_background(
    state: State<'_, AppState>,
    args: AppearanceImageArgs,
) -> Result<Response, AppError> {
    read_background(state.data()?, &args.image).map(Response::new)
}

/// 按文件头识别图片格式，返回扩展名。
fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// 只接受启动器生成的文件名，防止路径穿越。
fn is_image_name(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    stem.strip_prefix("bg-").is_some_and(|rest| {
        !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }) && matches!(ext, "png" | "jpg" | "webp")
}

fn unsupported(path: &Path) -> AppError {
    AppError::new(ErrorCode::AppearanceImageUnsupported)
        .with_param("max_mb", MAX_IMAGE_BYTES / 1024 / 1024)
        .with_detail(format!("not a supported image: {}", path.display()))
}

fn save_background_bytes(paths: &DataPaths, ext: &str, bytes: &[u8]) -> AppResult<String> {
    let dir = paths.ui_backgrounds_dir();
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut name = format!("bg-{millis}.{ext}");
    let mut n = 1;
    while dir.join(&name).exists() {
        name = format!("bg-{millis}-{n}.{ext}");
        n += 1;
    }
    let target = dir.join(&name);
    write_atomic(&target, bytes).map_err(|e| e.with_param("path", target.display()))?;
    Ok(name)
}

fn import_background(paths: &DataPaths, source: &Path) -> AppResult<AppearanceImported> {
    let size = fs::metadata(source)
        .map_err(|e| AppError::from(e).with_param("path", source.display()))?
        .len();
    if size > MAX_IMAGE_BYTES {
        return Err(unsupported(source));
    }
    let bytes =
        fs::read(source).map_err(|e| AppError::from(e).with_param("path", source.display()))?;
    let ext = image_extension(&bytes).ok_or_else(|| unsupported(source))?;

    let name = save_background_bytes(paths, ext, &bytes)?;
    let current = Config::load(&paths.config_file())?
        .config
        .appearance
        .background
        .image;
    prune(
        &paths.ui_backgrounds_dir(),
        &[Some(name.as_str()), current.as_deref()],
    );
    Ok(AppearanceImported { image: name })
}

fn theme_invalid(detail: impl AsRef<str>) -> AppError {
    AppError::new(ErrorCode::AppearanceThemeInvalid).with_detail(detail)
}

fn zip_io(err: zip::result::ZipError) -> AppError {
    match err {
        zip::result::ZipError::Io(e) => AppError::from(e),
        other => AppError::new(ErrorCode::CommonInternal).with_detail(other.to_string()),
    }
}

fn read_zip_entry<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
    max_bytes: u64,
) -> AppResult<Vec<u8>> {
    let entry = archive
        .by_name(name)
        .map_err(|e| theme_invalid(e.to_string()))?;
    if entry.size() > max_bytes {
        return Err(theme_invalid(format!("{name} exceeds size limit")));
    }
    let mut bytes = Vec::new();
    entry
        .take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| theme_invalid(e.to_string()))?;
    if bytes.len() as u64 > max_bytes {
        return Err(theme_invalid(format!(
            "{name} decompressed size exceeds limit"
        )));
    }
    Ok(bytes)
}

fn export_theme(paths: &DataPaths, dest: &Path) -> AppResult<()> {
    let Some(file_name) = dest.file_name() else {
        return Err(AppError::new(ErrorCode::CommonIo)
            .with_param("path", dest.display())
            .with_detail("dest has no file name"));
    };
    let config = Config::load(&paths.config_file())?.config;
    let widgets = layout::load_layout(&paths.ui_layout_file())?.widgets;

    let mut appearance = config.appearance;
    let mut bundled_image: Option<(String, Vec<u8>)> = None;
    if appearance.background.kind == BackgroundKind::Image {
        let loaded = appearance
            .background
            .image
            .as_deref()
            .and_then(|img| match read_background(paths, img) {
                Ok(bytes) => Some(Ok(bytes)),
                Err(e) if e.code == ErrorCode::AppearanceImageMissing => None,
                Err(e) => Some(Err(e)),
            })
            .transpose()?;
        if let Some(bytes) = loaded
            && bytes.len() as u64 <= MAX_IMAGE_BYTES
            && let Some(ext) = image_extension(&bytes)
        {
            let entry_name = format!("background.{ext}");
            appearance.background.image = Some(entry_name.clone());
            bundled_image = Some((entry_name, bytes));
        } else {
            appearance.background.kind = BackgroundKind::Default;
            appearance.background.image = None;
        }
    } else {
        appearance.background.image = None;
    }

    let manifest = ThemeManifest {
        schema: THEME_SCHEMA,
        theme: config.theme,
        appearance,
        widgets,
    };
    let mut manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    manifest_bytes.push(b'\n');

    if let Some(parent) = dest.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| AppError::from(e).with_param("path", parent.display()))?;
    }
    let mut part_name = file_name.to_os_string();
    part_name.push(".part");
    let part = dest.with_file_name(part_name);

    let result = (|| -> AppResult<()> {
        let file = File::create(&part)
            .map_err(|e| AppError::from(e).with_param("path", part.display()))?;
        let mut zip = ZipWriter::new(BufWriter::new(file));
        let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file(THEME_MANIFEST, deflated).map_err(zip_io)?;
        zip.write_all(&manifest_bytes)
            .map_err(|e| AppError::from(e).with_param("path", part.display()))?;
        if let Some((entry_name, img_bytes)) = &bundled_image {
            let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            zip.start_file(entry_name, stored).map_err(zip_io)?;
            zip.write_all(img_bytes)
                .map_err(|e| AppError::from(e).with_param("path", part.display()))?;
        }
        let mut writer = zip.finish().map_err(zip_io)?;
        writer
            .flush()
            .map_err(|e| AppError::from(e).with_param("path", part.display()))?;
        writer
            .into_inner()
            .map_err(|e| AppError::from(e.into_error()).with_param("path", part.display()))?
            .sync_all()
            .map_err(|e| AppError::from(e).with_param("path", part.display()))?;
        fs::rename(&part, dest)
            .map_err(|e| AppError::from(e).with_param("path", dest.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

fn import_theme(paths: &DataPaths, source: &Path) -> AppResult<AppearanceThemeImported> {
    let meta =
        fs::metadata(source).map_err(|e| AppError::from(e).with_param("path", source.display()))?;
    if !meta.is_file() {
        return Err(AppError::new(ErrorCode::CommonIo)
            .with_param("path", source.display())
            .with_detail("theme path is not a regular file"));
    }
    if meta.len() > MAX_THEME_ARCHIVE_BYTES {
        return Err(theme_invalid("archive exceeds size limit"));
    }

    let file =
        File::open(source).map_err(|e| AppError::from(e).with_param("path", source.display()))?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|e| theme_invalid(e.to_string()))?;
    if archive.len() > MAX_THEME_ENTRIES {
        return Err(theme_invalid("too many zip entries"));
    }
    let mut total_declared: u64 = 0;
    for index in 0..archive.len() {
        let entry = archive
            .by_index_raw(index)
            .map_err(|e| theme_invalid(e.to_string()))?;
        let Some(name) = std::str::from_utf8(entry.name_raw()).ok() else {
            return Err(theme_invalid("non-utf8 zip entry name"));
        };
        if entry.is_symlink()
            || entry.is_dir()
            || entry.enclosed_name().is_none()
            || name.contains('\\')
            || name.contains('/')
            || name.contains("..")
        {
            return Err(theme_invalid(format!("unsafe zip entry: {name}")));
        }
        total_declared = total_declared
            .checked_add(entry.size())
            .filter(|&sum| sum <= MAX_THEME_ARCHIVE_BYTES)
            .ok_or_else(|| theme_invalid("declared uncompressed size too large"))?;
    }

    let manifest_bytes = read_zip_entry(&mut archive, THEME_MANIFEST, MAX_THEME_JSON_BYTES)?;
    let raw: serde_json::Value =
        serde_json::from_slice(&manifest_bytes).map_err(|e| theme_invalid(e.to_string()))?;
    let obj = raw
        .as_object()
        .ok_or_else(|| theme_invalid("theme.json is not an object"))?;
    if obj.get("schema").and_then(serde_json::Value::as_u64) != Some(THEME_SCHEMA) {
        return Err(theme_invalid("unsupported or missing theme schema"));
    }
    if !obj.contains_key("theme") || !obj.contains_key("appearance") {
        return Err(theme_invalid("missing required theme or appearance field"));
    }
    let mut manifest: ThemeManifest =
        serde_json::from_value(raw).map_err(|e| theme_invalid(e.to_string()))?;

    let bundled_image = match manifest.appearance.background.kind {
        BackgroundKind::Image => {
            let entry_name = manifest
                .appearance
                .background
                .image
                .as_deref()
                .ok_or_else(|| theme_invalid("image background missing image entry"))?;
            let expected_ext = match entry_name {
                "background.png" => "png",
                "background.jpg" => "jpg",
                "background.webp" => "webp",
                _ => return Err(theme_invalid("invalid background image entry name")),
            };
            let img_bytes = read_zip_entry(&mut archive, entry_name, MAX_IMAGE_BYTES)?;
            if image_extension(&img_bytes) != Some(expected_ext) {
                return Err(theme_invalid("background image header mismatch"));
            }
            Some((expected_ext, img_bytes))
        }
        _ => {
            if manifest.appearance.background.image.is_some() {
                return Err(theme_invalid(
                    "unexpected image field for non-image background",
                ));
            }
            None
        }
    };
    manifest.appearance.background.image = None;

    if !accent_valid(manifest.appearance.accent.as_deref())
        || manifest.appearance.material_opacity > 100
        || !background_valid(&manifest.appearance.background)
    {
        return Err(theme_invalid("appearance value out of range"));
    }
    if let Some(accent) = &mut manifest.appearance.accent {
        accent.make_ascii_uppercase();
    }
    manifest.appearance.background.color.make_ascii_uppercase();

    if let Some(widgets) = &manifest.widgets {
        layout::validate_layout(widgets).map_err(|_| theme_invalid("invalid widget layout"))?;
    }

    let saved_image = if let Some((ext, bytes)) = &bundled_image {
        Some(save_background_bytes(paths, ext, bytes)?)
    } else {
        None
    };
    manifest.appearance.background.image = saved_image.clone();

    let config_path = paths.config_file();
    let mut config = Config::load(&config_path)?.config;
    config.theme = manifest.theme;
    config.appearance = manifest.appearance;
    if let Err(err) = config.save(&config_path) {
        if let Some(img) = &saved_image {
            let _ = fs::remove_file(paths.ui_backgrounds_dir().join(img));
        }
        return Err(err);
    }
    if let Some(img) = &saved_image {
        prune(&paths.ui_backgrounds_dir(), &[Some(img.as_str())]);
    }

    let layout_updated = if let Some(widgets) = &manifest.widgets {
        layout::save_layout(paths, widgets)?;
        true
    } else {
        false
    };

    Ok(AppearanceThemeImported {
        settings: LauncherSettings::from_config(&config),
        layout_updated,
    })
}

/// 删除背景目录中除 `keep` 之外的启动器图片；删除失败只记录日志。
fn prune(dir: &Path, keep: &[Option<&str>]) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_image_name(&name) || keep.contains(&Some(name.as_str())) {
            continue;
        }
        if let Err(e) = fs::remove_file(entry.path()) {
            tracing::warn!(file = %name, error = %e, "删除旧背景图片失败");
        }
    }
}

fn read_background(paths: &DataPaths, image: &str) -> AppResult<Vec<u8>> {
    let missing = || AppError::new(ErrorCode::AppearanceImageMissing).with_param("image", image);
    if !is_image_name(image) {
        return Err(missing().with_detail("invalid background file name"));
    }
    fs::read(paths.ui_backgrounds_dir().join(image)).map_err(|e| match e.kind() {
        ErrorKind::NotFound => missing(),
        _ => AppError::from(e).with_param("path", image),
    })
}

/// 检查背景设置的取值范围，供 `settings_set` 使用。
pub(crate) fn background_valid(background: &BackgroundConfig) -> bool {
    let color = &background.color;
    let color_ok = color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    color_ok
        && background.image.as_deref().is_none_or(is_image_name)
        && background.opacity <= 100
        && background.blur <= MAX_BLUR
        && (-100..=100).contains(&background.mask)
        && background.card_opacity <= 100
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    const WEBP: &[u8] = b"RIFF\x10\0\0\0WEBPVP8 ";

    fn write_source(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn detects_supported_formats() {
        assert_eq!(image_extension(PNG), Some("png"));
        assert_eq!(image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(image_extension(WEBP), Some("webp"));
        assert_eq!(image_extension(b"GIF89a"), None);
        assert_eq!(image_extension(b"RIFF"), None);
    }

    #[test]
    fn image_names_cannot_escape_the_directory() {
        assert!(is_image_name("bg-1700000000000.png"));
        assert!(is_image_name("bg-1700000000000-2.webp"));
        for bad in [
            "../bg-1.png",
            "bg-.png",
            "bg-1.gif",
            "a.png",
            "bg-1/../x.png",
            "bg-1",
        ] {
            assert!(!is_image_name(bad), "{bad}");
        }
    }

    #[test]
    fn import_copies_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let source = write_source(dir.path(), "photo.webp", WEBP);

        let imported = import_background(&paths, &source).unwrap();
        assert!(imported.image.ends_with(".webp"));
        assert_eq!(read_background(&paths, &imported.image).unwrap(), WEBP);
    }

    #[test]
    fn import_keeps_new_and_current_images_only() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let source = write_source(dir.path(), "a.png", PNG);

        let first = import_background(&paths, &source).unwrap().image;
        let mut config = Config::default();
        config.appearance.background.image = Some(first.clone());
        config.save(&paths.config_file()).unwrap();

        let second = import_background(&paths, &source).unwrap().image;
        let third = import_background(&paths, &source).unwrap().image;
        let backgrounds = paths.ui_backgrounds_dir();
        assert!(backgrounds.join(&first).exists());
        assert!(!backgrounds.join(&second).exists());
        assert!(backgrounds.join(&third).exists());
    }

    #[test]
    fn rejects_unsupported_or_oversized_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let gif = write_source(dir.path(), "a.gif", b"GIF89a....");
        let err = import_background(&paths, &gif).unwrap_err();
        assert_eq!(err.code, ErrorCode::AppearanceImageUnsupported);
        assert_eq!(err.params.get("max_mb").map(String::as_str), Some("32"));

        let big = dir.path().join("big.png");
        let file = fs::File::create(&big).unwrap();
        file.set_len(MAX_IMAGE_BYTES + 1).unwrap();
        let err = import_background(&paths, &big).unwrap_err();
        assert_eq!(err.code, ErrorCode::AppearanceImageUnsupported);

        let err = import_background(&paths, &dir.path().join("none.png")).unwrap_err();
        assert_eq!(err.code, ErrorCode::CommonIo);
    }

    #[test]
    fn deleted_image_is_reported_missing() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        for image in ["bg-1.png", "../config.json"] {
            let err = read_background(&paths, image).unwrap_err();
            assert_eq!(err.code, ErrorCode::AppearanceImageMissing);
            assert_eq!(err.params.get("image").map(String::as_str), Some(image));
        }
    }

    #[test]
    fn validates_background_ranges() {
        assert!(background_valid(&BackgroundConfig::default()));
        let cases: [fn(&mut BackgroundConfig); 7] = [
            |b| b.color = "blue".to_owned(),
            |b| b.image = Some("../x.png".to_owned()),
            |b| b.opacity = 101,
            |b| b.blur = MAX_BLUR + 1,
            |b| b.mask = -101,
            |b| b.mask = 101,
            |b| b.card_opacity = 101,
        ];
        for change in cases {
            let mut background = BackgroundConfig::default();
            change(&mut background);
            assert!(!background_valid(&background));
        }
    }

    fn write_theme_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut zip = ZipWriter::new(File::create(path).unwrap());
        for (name, data) in entries {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }

    fn test_widget(uid: &str, kind: &str, w: u32, h: u32) -> WidgetPlacement {
        WidgetPlacement {
            uid: uid.to_owned(),
            kind: kind.to_owned(),
            x: 0,
            y: 0,
            w,
            h,
            settings: serde_json::Map::new(),
        }
    }

    #[test]
    fn theme_export_and_import_roundtrip_with_image_and_layout() {
        let dir = tempfile::tempdir().unwrap();
        let src_paths = DataPaths::at(dir.path().join("src"));
        let imported_bg =
            import_background(&src_paths, &write_source(dir.path(), "bg.png", PNG)).unwrap();

        let mut config = Config {
            language: "en-US".to_owned(),
            theme: ThemeMode::Dark,
            ..Config::default()
        };
        config.appearance.accent = Some("#0078D4".to_owned());
        config.appearance.window_material = false;
        config.appearance.background.kind = BackgroundKind::Image;
        config.appearance.background.image = Some(imported_bg.image);
        config.appearance.background.blur = 12;
        config.appearance.background.card_opacity = 70;
        config.save(&src_paths.config_file()).unwrap();

        let widgets = vec![test_widget("w1", "start-game", 8, 4)];
        layout::save_layout(&src_paths, &widgets).unwrap();

        let pack = dir.path().join("custom.tmcltheme");
        export_theme(&src_paths, &pack).unwrap();
        assert!(pack.is_file() && !dir.path().join("custom.tmcltheme.part").exists());

        let dst_paths = DataPaths::at(dir.path().join("dst"));
        let mut dst_cfg = Config {
            language: "zh-CN".to_owned(),
            ..Config::default()
        };
        dst_cfg.memory.max_mb = 8192;
        let old_bg = import_background(&dst_paths, &write_source(dir.path(), "old.webp", WEBP))
            .unwrap()
            .image;
        dst_cfg.appearance.background.image = Some(old_bg.clone());
        dst_cfg.save(&dst_paths.config_file()).unwrap();

        let res = import_theme(&dst_paths, &pack).unwrap();
        assert!(res.layout_updated);
        assert_eq!(res.settings.theme, ThemeMode::Dark);
        assert_eq!(res.settings.appearance.accent.as_deref(), Some("#0078D4"));
        assert_eq!(res.settings.appearance.background.blur, 12);
        assert_eq!(res.settings.memory.max_mb, 8192);
        let new_img = res.settings.appearance.background.image.as_deref().unwrap();
        assert_eq!(read_background(&dst_paths, new_img).unwrap(), PNG);
        assert!(!dst_paths.ui_backgrounds_dir().join(old_bg).exists());
        assert_eq!(
            Config::load(&dst_paths.config_file())
                .unwrap()
                .config
                .language,
            "zh-CN"
        );
        assert_eq!(
            layout::load_layout(&dst_paths.ui_layout_file())
                .unwrap()
                .widgets,
            Some(widgets)
        );
    }

    #[test]
    fn export_without_layout_or_missing_image_falls_back_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let mut config = Config::default();
        config.appearance.background.kind = BackgroundKind::Image;
        config.appearance.background.image = Some("bg-missing.png".to_owned());
        config.save(&paths.config_file()).unwrap();

        let pack = dir.path().join("fallback.tmcltheme");
        export_theme(&paths, &pack).unwrap();

        let dst = DataPaths::at(dir.path().join("dst"));
        let existing = vec![test_widget("keep", "news", 6, 4)];
        layout::save_layout(&dst, &existing).unwrap();

        let res = import_theme(&dst, &pack).unwrap();
        assert!(!res.layout_updated);
        assert_eq!(
            res.settings.appearance.background.kind,
            BackgroundKind::Default
        );
        assert_eq!(res.settings.appearance.background.image, None);
        assert_eq!(
            layout::load_layout(&dst.ui_layout_file()).unwrap().widgets,
            Some(existing)
        );
    }

    #[test]
    fn rejects_invalid_theme_packs_without_modifying_data() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let initial = Config {
            theme: ThemeMode::Light,
            ..Config::default()
        };
        initial.save(&paths.config_file()).unwrap();

        let not_zip = write_source(dir.path(), "bad.tmcltheme", b"not a zip");
        assert_eq!(
            import_theme(&paths, &not_zip).unwrap_err().code,
            ErrorCode::AppearanceThemeInvalid
        );

        type ZipEntry<'a> = (&'a str, &'a [u8]);
        let img_manifest = br#"{"schema":1,"theme":"dark","appearance":{"background":{"kind":"image","image":"background.png"}}}"#;
        let bad_widget = br#"{"schema":1,"theme":"dark","appearance":{},"widgets":[{"uid":"a","type":"news","x":11,"y":0,"w":4,"h":3}]}"#;
        let bad_cases: &[(&str, &[ZipEntry<'_>])] = &[
            ("no_manifest", &[("other.txt", b"x")]),
            (
                "bad_schema",
                &[(
                    "theme.json",
                    br#"{"schema":2,"theme":"dark","appearance":{}}"#,
                )],
            ),
            (
                "missing_field",
                &[("theme.json", br#"{"schema":1,"theme":"dark"}"#)],
            ),
            (
                "bad_accent",
                &[(
                    "theme.json",
                    br#"{"schema":1,"theme":"dark","appearance":{"accent":"red"}}"#,
                )],
            ),
            (
                "bad_blur",
                &[(
                    "theme.json",
                    br#"{"schema":1,"theme":"dark","appearance":{"background":{"blur":99}}}"#,
                )],
            ),
            (
                "bad_header",
                &[("theme.json", img_manifest), ("background.png", WEBP)],
            ),
            (
                "traversal",
                &[
                    (
                        "theme.json",
                        br#"{"schema":1,"theme":"dark","appearance":{}}"#,
                    ),
                    ("../escape.txt", b"x"),
                ],
            ),
            ("bad_widget", &[("theme.json", bad_widget)]),
        ];
        for (name, entries) in bad_cases {
            let path = dir.path().join(format!("{name}.tmcltheme"));
            write_theme_zip(&path, entries);
            assert_eq!(
                import_theme(&paths, &path).unwrap_err().code,
                ErrorCode::AppearanceThemeInvalid,
                "{name}"
            );
        }
        assert_eq!(
            Config::load(&paths.config_file()).unwrap().config.theme,
            ThemeMode::Light
        );
    }
}
