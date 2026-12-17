use super::*;

#[test]
fn account_photo_actions_in_the_start_flyout() {
    for (remove, scale) in [(false, 1.0), (true, 1.0), (false, 1.5), (true, 1.5)] {
        let mut d = dock(Lang::Ru);
        d.set_window(1920.0, 1000.0);
        if remove {
            d.widgets.data.apply("start:avatar", serde_json::json!({"key":"test-avatar", "src":"data:image/png;base64,AAAA"}));
        }
        assert!(d.toggle_start());
        let draw = |d: &mut Dock| d.frame(1.0 / 60.0, &mut Fixed, scale);
        assert!(draw(&mut d).acts.contains(&Act::LoadAvatar));
        for _ in 0..50 { draw(&mut d); }
        let menu = draw(&mut d);
        let glyph = menu.texts.iter().find(|t| t.text == "\u{E77B}").unwrap();
        let face = ((glyph.x + glyph.style.size * 0.25) / scale, (glyph.y + glyph.style.size * 0.65) / scale);
        click(&mut d, Button::Right, face);
        let f = draw(&mut d);
        let label = if remove { "Убрать фото" } else { "Выбрать фото…" };
        let action = f.texts.iter().find(|t| t.text == label).expect("right click shows photo controls");
        assert!(!f.acts.iter().any(|a| matches!(a, Act::Open(_))));
        assert_eq!(f.texts.iter().any(|t| t.text == "Убрать фото"), remove);
        let point = (action.x / scale + 4.0, (action.y + action.style.size * 0.65) / scale);
        click(&mut d, Button::Left, point);
        let f = draw(&mut d);
        assert!(f.acts.contains(&Act::ChangeAvatar { remove, lang: Lang::Ru }), "{remove} {point:?} {face:?} {:?}", f.acts);
        assert_eq!(d.widgets.menu_open(), remove);
        if remove {
            d.widgets.data.apply("start:avatar", serde_json::Value::Null);
            draw(&mut d);
            click(&mut d, Button::Left, face);
            assert!(draw(&mut d).acts.contains(&Act::Open("ms-settings:yourinfo".into())));
        }
    }
}
