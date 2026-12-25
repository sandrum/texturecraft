//! The web build's `?brightness=` level shows for the run, and the saved settings keep the user's own level (#1447)

use egui_kittest::Harness;
use texturecraft_ui_egui::theme::Brightness;
use texturecraft_ui_egui::{TextureCraftApp, UiState};

/// Settings storage in memory, as the browser's would hold them
#[derive(Default)]
struct MemoryStorage(std::collections::HashMap<String, String>);

impl eframe::Storage for MemoryStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

/// The brightness level the app saves now
fn saved_level(harness: &mut Harness<'_, TextureCraftApp>) -> Brightness {
    let mut storage = MemoryStorage::default();
    eframe::App::save(harness.state_mut(), &mut storage);
    serde_json::from_str::<UiState>(&storage.0["ui.json"]).expect("the UI state was saved").prefs.brightness
}

/// Whether the last frame painted a rectangle in `level`'s chrome colour, the surface of the bars and panels
fn paints_chrome_of(harness: &Harness<'_, TextureCraftApp>, level: Brightness) -> bool {
    let (theme, mode) = level.theme();
    let name = theme.as_str().trim_start_matches("craft.");
    let chrome = craft::ui::testing::style::tokens_named(name, mode, craft::theme::Contrast::Standard).color.surface.chrome;
    harness
        .output()
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill.a() > 0 && craft::theme::Rgba(rect.fill.to_array()) == chrome))
}

#[test]
fn the_page_brightness_shows_for_the_run_and_the_saved_level_stays_the_users_until_they_pick_one() {
    let session = texturecraft_engine::Session::closed().unwrap();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1280.0, 720.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|context| TextureCraftApp::new(context, session));
    harness.run_steps(2);
    let own = harness.state().ui.prefs.brightness;
    assert_ne!(own, Brightness::Light, "the user's own level is not the page's");
    assert!(!paints_chrome_of(&harness, Brightness::Light), "the interface starts in the user's own level");

    harness.state_mut().use_page_brightness(Brightness::Light);
    harness.run_steps(2);
    assert!(paints_chrome_of(&harness, Brightness::Light), "the interface shows the page's level");
    assert_eq!(harness.state().ui.prefs.brightness, Brightness::Light, "Settings shows the level on screen");
    assert_eq!(saved_level(&mut harness), own, "the saved settings keep the user's own level");
    assert_eq!(harness.state().ui.prefs.brightness, Brightness::Light, "saving leaves the page's level on screen");

    // The user picks a level, as Settings and the Brightness menu do
    harness.state_mut().ui.prefs.brightness = Brightness::Dark;
    harness.run_steps(1);
    assert_eq!(saved_level(&mut harness), Brightness::Dark, "a level the user picks is saved");
}
