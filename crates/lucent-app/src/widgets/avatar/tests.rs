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
