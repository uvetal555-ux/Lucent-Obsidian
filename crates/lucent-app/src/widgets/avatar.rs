//! Per-user photo, separate from the Windows account, the Start button and Lucent layout profiles.
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use lucent_core::{host::HostRef, i18n::Lang};
use serde_json::{Value, json};

const SIDE: u32 = 128;
const MAX_PNG: u64 = 128 * 1024;
const TOPIC: &str = "start:avatar";
// Don't block the action runner while Windows is displaying the file dialog.
static EDIT: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

pub fn labels(lang: Lang) -> (&'static str, &'static str, &'static str) {
    match lang {
        Lang::Ru => ("Выбрать фото…", "Убрать фото", "Не удалось изменить фото. Проверьте файл и права на запись. Максимум 25 МБ."),
        Lang::Fr => ("Choisir une photo…", "Retirer la photo", "Vérifiez le fichier (25 Mo maximum) et les droits en écriture."),
        _ => ("Choose photo…", "Remove photo", "Check the image (25 MB maximum) and write permissions."),
    }
}

fn path() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    dir.is_absolute().then(|| dir.join("lucent-obsidian").join("start-avatar.png"))
}

// Only the first frame is used. Apply camera orientation before cropping and strip metadata.
fn thumbnail(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif)) {
        return None;
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let (w, h) = decoder.dimensions();
    let side = w.min(h);
    if side == 0 || u64::from(w) * u64::from(h) > 50_000_000 || decoder.total_bytes() > 256 * 1024 * 1024 {
        return None;
    }
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);
    let square = image.crop_imm((image.width() - side) / 2, (image.height() - side) / 2, side, side);
    let photo = square.thumbnail_exact(SIDE, SIDE).into_rgba8();
    let mut out = Cursor::new(Vec::new());
    photo.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(MAX_PNG + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_PNG || image::guess_format(&bytes).ok()? != ImageFormat::Png {
        return None;
    }
    let reader = ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png);
    if reader.into_dimensions().ok()? != (SIDE, SIDE) {
        return None;
    }
    Some(bytes)
}

// Only publish the new picture after the file has been replaced successfully.
fn store(path: &Path, photo: Option<&[u8]>) -> std::io::Result<()> {
    let Some(bytes) = photo else {
        return match fs::remove_file(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    };
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn payload(photo: Option<&[u8]>) -> Value {
    let Some(bytes) = photo else { return Value::Null };
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    json!({ "key": format!("start-avatar:{:x}", hash.finish()), "src": format!("data:image/png;base64,{data}") })
}

pub fn load(host: &HostRef) {
    let Some(_guard) = EDIT.try_lock() else { return };
    let photo = path().and_then(|p| read(&p));
    host.emit(TOPIC, payload(photo.as_deref()));
}

pub fn change(host: &HostRef, remove: bool, title: &str) -> Result<(), ()> {
    let Some(_guard) = EDIT.try_lock() else { return Ok(()) };
    let path = path().ok_or(())?;
    let photo = if remove {
        None
    } else {
        let Some((_, bytes)) = super::act::pick_bytes(0, title).map_err(|_| ())? else { return Ok(()) };
        Some(thumbnail(&bytes).ok_or(())?)
    };
    store(&path, photo.as_deref()).map_err(|_| ())?;
    host.emit(TOPIC, payload(photo.as_deref()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(color: u8) -> Vec<u8> {
        let img = image::RgbImage::from_fn(400, 200, |x, _| {
            if (100..300).contains(&x) { image::Rgb([color, 0, 0]) } else { image::Rgb([0, 255, 0]) }
        });
        let mut png = Cursor::new(Vec::new());
        img.write_to(&mut png, ImageFormat::Png).unwrap();
        thumbnail(&png.into_inner()).unwrap()
    }

    #[test]
    fn crop_and_picture_cache() {
        let a = fixture(200);
        let img = image::load_from_memory(&a).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (SIDE, SIDE));
        assert!(img.pixels().all(|p| p.0 == [200, 0, 0]));
        let data = payload(Some(&a));
        assert_eq!(crate::ui::icons::picture_bytes(data["src"].as_str().unwrap()).unwrap(), a);
        assert!(crate::ui::icons::picture_mips(&a).is_some());
        assert_ne!(data["key"], payload(Some(&fixture(25)))["key"]);
        assert!(payload(None).is_null());
        assert!(thumbnail(b"not an image").is_none());
    }

    #[test]
    fn save_replace_and_remove() {
        let dir = std::env::temp_dir().join(format!("lucent-avatar-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("face.png");
        for photo in [fixture(100), fixture(255)] {
            store(&p, Some(&photo)).unwrap();
            assert_eq!(read(&p).unwrap(), photo);
        }
        store(&p, None).unwrap();
        assert!(!p.exists());
        store(&p, None).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
