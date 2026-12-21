//! Общий импорт файлов UKeyAnimate и UDrawThis: растровые форматы, PSD со слоями и SVG.
//!
//! Модуль только читает файл; во что превращать результат (части, слои, фигуры) решает
//! программа. Порядок слоёв везде — снизу вверх, как список отрисовки.

use std::fmt;
use std::path::Path;

use image::RgbaImage;

/// `resvg` (и через него `usvg`, `tiny_skia`) — для разбора SVG в программе.
pub use resvg;

/// Расширения, которые принимает импорт (нижним регистром) — для фильтра диалога
/// и проверки перетаскиваемых файлов.
pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tga", "gif", "qoi", "psd", "svg"];

/// Растровые расширения (без PSD и SVG).
pub const RASTER: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tga", "gif", "qoi"];

/// Слой PSD: картинка размером со свою рамку и её место на холсте документа.
#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    pub image: RgbaImage,
    /// Левый верхний угол картинки на холсте PSD (может быть за краем).
    pub left: i32,
    pub top: i32,
    pub visible: bool,
    /// Непрозрачность слоя 0…255 (в пиксели не вписана).
    pub opacity: u8,
    /// Группа, в которой лежит слой (`Group::id`).
    pub group: Option<u32>,
}

/// Группа (папка) PSD.
#[derive(Debug, Clone)]
pub struct Group {
    pub id: u32,
    pub name: String,
    pub parent: Option<u32>,
    pub visible: bool,
}

/// Документ со слоями.
#[derive(Debug, Clone)]
pub struct Layered {
    pub width: u32,
    pub height: u32,
    /// Снизу вверх.
    pub layers: Vec<Layer>,
    /// Внешние раньше вложенных.
    pub groups: Vec<Group>,
}

/// Что получилось из файла.
#[derive(Debug, Clone)]
pub enum Imported {
    /// Одна картинка (PNG, JPEG, …; у GIF — первый кадр).
    Raster(RgbaImage),
    /// PSD со слоями.
    Layered(Layered),
    /// SVG как есть: UDrawThis переводит его в фигуры, UKeyAnimate — растрирует
    /// (`rasterize_svg`).
    Svg(Vec<u8>),
}

/// Почему файл не импортирован. Текст — по-русски, программа переводит его своим `tr`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    /// Формат не из `EXTENSIONS`.
    Unsupported,
    /// Не удалось прочитать файл.
    Read(String),
    /// Файл повреждён или вариант формата не поддерживается.
    Decode(String),
    /// PSD не 8 бит RGB.
    PsdMode,
}

impl ImportError {
    /// Короткое русское описание (ключ перевода) без подробностей.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self {
            Self::Unsupported => "Формат не поддерживается",
            Self::Read(_) => "Не удалось прочитать файл",
            Self::Decode(_) => "Файл повреждён или этот вариант формата не поддерживается",
            Self::PsdMode => "Поддерживаются PSD 8 бит в RGB",
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(e) | Self::Decode(e) => write!(f, "{}: {e}", self.message()),
            _ => f.write_str(self.message()),
        }
    }
}

impl std::error::Error for ImportError {}

/// Расширение файла нижним регистром.
#[must_use]
pub fn extension(path: &Path) -> Option<String> {
    path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase)
}

/// Принимает ли импорт этот файл (по расширению).
#[must_use]
pub fn is_supported(path: &Path) -> bool {
    extension(path).is_some_and(|e| EXTENSIONS.contains(&e.as_str()))
}

/// Читает файл импорта.
///
/// # Errors
/// Неизвестный формат, ошибка чтения или разбора.
pub fn load(path: &Path) -> Result<Imported, ImportError> {
    let ext = extension(path).ok_or(ImportError::Unsupported)?;
    if !EXTENSIONS.contains(&ext.as_str()) {
        return Err(ImportError::Unsupported);
    }
    let bytes = std::fs::read(path).map_err(|e| ImportError::Read(e.to_string()))?;
    match ext.as_str() {
        "psd" => load_psd(&bytes).map(Imported::Layered),
        "svg" => {
            // проверяем сразу, чтобы ошибка была при импорте, а не позже
            parse_svg(&bytes)?;
            Ok(Imported::Svg(bytes))
        }
        _ => decode_raster(&bytes).map(Imported::Raster),
    }
}

/// Растровая картинка из байтов (формат — по содержимому).
///
/// # Errors
/// Файл не распознан или повреждён.
pub fn decode_raster(bytes: &[u8]) -> Result<RgbaImage, ImportError> {
    image::load_from_memory(bytes).map(|i| i.to_rgba8()).map_err(|e| ImportError::Decode(e.to_string()))
}

/// PSD: слои снизу вверх, каждый — по своей рамке.
///
/// # Errors
/// Не PSD, не 8 бит RGB или повреждён.
pub fn load_psd(bytes: &[u8]) -> Result<Layered, ImportError> {
    let psd = psd::Psd::from_bytes(bytes).map_err(|e| ImportError::Decode(e.to_string()))?;
    if !matches!(psd.depth(), psd::PsdDepth::Eight) || !matches!(psd.color_mode(), psd::ColorMode::Rgb) {
        return Err(ImportError::PsdMode);
    }
    let (w, h) = (psd.width(), psd.height());
    let mut layers = Vec::new();
    // `psd` отдаёт слои сверху вниз
    for layer in psd.layers().iter().rev() {
        let full = layer.rgba();
        let Some(canvas) = RgbaImage::from_raw(w, h, full) else { continue };
        // рамка слоя, обрезанная по холсту
        let x0 = layer.layer_left().clamp(0, w as i32);
        let y0 = layer.layer_top().clamp(0, h as i32);
        let x1 = (layer.layer_right() + 1).clamp(0, w as i32);
        let y1 = (layer.layer_bottom() + 1).clamp(0, h as i32);
        if x1 <= x0 || y1 <= y0 {
            continue; // пустой слой
        }
        let image = image::imageops::crop_imm(&canvas, x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32).to_image();
        layers.push(Layer {
            name: clean_name(layer.name()),
            image,
            left: x0,
            top: y0,
            visible: layer.visible(),
            opacity: layer.opacity(),
            group: layer.parent_id(),
        });
    }
    if layers.is_empty() {
        // PSD без слоёв (один фон) — сведённая картинка
        if let Some(image) = RgbaImage::from_raw(w, h, psd.rgba()) {
            layers.push(Layer { name: "Background".into(), image, left: 0, top: 0, visible: true, opacity: 255, group: None });
        }
    }
    let mut groups: Vec<Group> = psd
        .group_ids_in_order()
        .iter()
        .filter_map(|id| psd.groups().get(id))
        .map(|g| Group { id: g.id(), name: clean_name(g.name()), parent: g.parent_id(), visible: g.visible() })
        .collect();
    // внешние раньше вложенных: по глубине
    let depth = |g: &Group| {
        let mut d = 0;
        let mut p = g.parent;
        while let Some(id) = p {
            d += 1;
            p = groups_parent(&psd, id);
            if d > 64 {
                break;
            }
        }
        d
    };
    groups.sort_by_key(depth);
    Ok(Layered { width: w, height: h, layers, groups })
}

/// Имя слоя без служебных нулевых байтов, которыми некоторые программы добивают строку.
fn clean_name(name: &str) -> String {
    name.trim_end_matches('\0').trim().to_owned()
}

fn groups_parent(psd: &psd::Psd, id: u32) -> Option<u32> {
    psd.groups().get(&id).and_then(|g| g.parent_id())
}

fn svg_options() -> resvg::usvg::Options<'static> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    opt
}

/// Папка данных программы (`$XDG_DATA_HOME/<app>` или `~/.local/share/<app>`) — туда
/// UKeyAnimate кладёт PNG из импорта, пока у проекта нет своей папки.
#[must_use]
pub fn data_dir(app: &str) -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))?;
    Some(base.join(app))
}

/// Имя файла из имени слоя: без разделителей путей и управляющих символов.
#[must_use]
pub fn file_stem(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c }).collect();
    let s = s.trim().trim_matches('.').to_owned();
    if s.is_empty() {
        "image".to_owned()
    } else {
        s
    }
}

/// Свободный путь `<dir>/<stem>.png`, `<stem>-2.png`, … — существующие файлы не перезаписываются.
#[must_use]
pub fn unique_png(dir: &Path, stem: &str) -> std::path::PathBuf {
    let stem = file_stem(stem);
    let mut path = dir.join(format!("{stem}.png"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem}-{n}.png"));
        n += 1;
    }
    path
}

/// Записывает PNG в свободный путь в `dir` (папка создаётся).
///
/// # Errors
/// Папку или файл не удалось записать.
pub fn save_png(image: &RgbaImage, dir: &Path, stem: &str) -> Result<std::path::PathBuf, ImportError> {
    std::fs::create_dir_all(dir).map_err(|e| ImportError::Read(e.to_string()))?;
    let path = unique_png(dir, stem);
    image.save_with_format(&path, image::ImageFormat::Png).map_err(|e| ImportError::Read(e.to_string()))?;
    Ok(path)
}

/// Картинка, вставленная из буфера обмена (`egui::Event::PasteImage` по Ctrl+V).
#[must_use]
pub fn pasted_image(image: &egui::ColorImage) -> RgbaImage {
    let [w, h] = image.size;
    let bytes = image.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    RgbaImage::from_raw(w as u32, h as u32, bytes).unwrap_or_default()
}

/// Файлы, брошенные на окно в этом кадре, которые принимает импорт.
#[must_use]
pub fn dropped_files(ctx: &egui::Context) -> Vec<std::path::PathBuf> {
    ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| is_supported(p)).collect())
}

/// Над окном несут файлы — для подсветки «бросьте сюда».
#[must_use]
pub fn files_hovering(ctx: &egui::Context) -> bool {
    ctx.input(|i| !i.raw.hovered_files.is_empty())
}

/// Пока над окном несут файлы — рамка `accent` по краю окна и подпись по центру.
pub fn drop_overlay(ctx: &egui::Context, text: &str) {
    if !files_hovering(ctx) {
        return;
    }
    let rect = ctx.content_rect().shrink(6.0);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("uare-import-drop")));
    let p = crate::theme::p();
    painter.rect_filled(rect, crate::theme::WINDOW_RADIUS, p.accent.gamma_multiply(0.08));
    painter.rect_stroke(rect, crate::theme::WINDOW_RADIUS, egui::Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, text, crate::theme::title(), p.text);
}

/// Разбирает SVG (текст — кривыми системных шрифтов).
///
/// # Errors
/// Не SVG или повреждён.
pub fn parse_svg(bytes: &[u8]) -> Result<resvg::usvg::Tree, ImportError> {
    resvg::usvg::Tree::from_data(bytes, &svg_options()).map_err(|e| ImportError::Decode(e.to_string()))
}

/// SVG в картинку: собственный размер документа × `scale`, не больше 8192 по стороне.
///
/// # Errors
/// SVG не разбирается или размер нулевой.
pub fn rasterize_svg(bytes: &[u8], scale: f32) -> Result<RgbaImage, ImportError> {
    let tree = parse_svg(bytes)?;
    let size = tree.size();
    let scale = scale.min(8192.0 / size.width().max(size.height()).max(1.0));
    let (w, h) = ((size.width() * scale).ceil() as u32, (size.height() * scale).ceil() as u32);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| ImportError::Decode("empty SVG".into()))?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    // tiny-skia хранит премультиплицированные цвета
    let mut out = RgbaImage::new(pixmap.width(), pixmap.height());
    for (dst, src) in out.pixels_mut().zip(pixmap.pixels()) {
        let c = src.demultiply();
        *dst = image::Rgba([c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_extensions() {
        assert!(is_supported(Path::new("a/B.PNG")));
        assert!(is_supported(Path::new("x.psd")));
        assert!(is_supported(Path::new("x.svg")));
        assert!(!is_supported(Path::new("x.ai")));
        assert!(!is_supported(Path::new("noext")));
    }

    #[test]
    fn raster_roundtrip() {
        let img = RgbaImage::from_pixel(3, 2, image::Rgba([10, 20, 30, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img.clone()).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        assert_eq!(decode_raster(&png).unwrap(), img);
    }

    #[test]
    fn svg_rasterizes_at_own_size() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="#ff0000"/></svg>"##;
        let img = rasterize_svg(svg, 1.0).unwrap();
        assert_eq!(img.dimensions(), (20, 10));
        assert_eq!(img.get_pixel(5, 5).0, [255, 0, 0, 255]);
        let img = rasterize_svg(svg, 2.0).unwrap();
        assert_eq!(img.dimensions(), (40, 20));
    }

    #[test]
    fn psd_layers_with_positions_and_group() {
        // tests/data/two_layers.psd: группа «hero», в ней сверху «head» (10×10 синий, 50 %),
        // снизу «body» (20×20 красный); холст 40×30
        let doc = load_psd(include_bytes!("../tests/data/two_layers.psd")).unwrap();
        assert_eq!((doc.width, doc.height), (40, 30));
        let names: Vec<&str> = doc.layers.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["body", "head"]);
        let body = &doc.layers[0];
        assert_eq!((body.left, body.top, body.image.dimensions()), (5, 10, (20, 20)));
        assert_eq!(body.image.get_pixel(3, 3).0, [255, 0, 0, 255]);
        let head = &doc.layers[1];
        assert_eq!((head.left, head.top, head.image.dimensions()), (20, 0, (10, 10)));
        assert!(head.opacity < 200);
        assert_eq!(doc.groups.len(), 1);
        assert_eq!(doc.groups[0].name, "hero");
        assert_eq!(body.group, Some(doc.groups[0].id));
        assert_eq!(head.group, Some(doc.groups[0].id));
    }

    #[test]
    fn save_png_does_not_overwrite() {
        let dir = std::env::temp_dir().join(format!("uare-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let img = RgbaImage::new(1, 1);
        let a = save_png(&img, &dir, "a/b:c").unwrap();
        let b = save_png(&img, &dir, "a/b:c").unwrap();
        assert_eq!(a.file_name().unwrap(), "a_b_c.png");
        assert_eq!(b.file_name().unwrap(), "a_b_c-2.png");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(matches!(decode_raster(b"nope"), Err(ImportError::Decode(_))));
        assert!(load_psd(b"nope").is_err());
        assert!(parse_svg(b"nope").is_err());
    }
}
