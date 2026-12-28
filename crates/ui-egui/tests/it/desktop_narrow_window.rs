//! Fork 572baa58f: the phone layout (`narrow`, below `PHONE_WIDTH`) applies only to the web app.
//! A narrow desktop window keeps the desktop layout: the rulers, the title bar's search box and
//! the full Options pane list.

use serde_json::json;
use wordcraft_engine::Session;
use wordcraft_ui_egui::{PHONE_WIDTH, Services, WordApp};

fn harness(width: f32) -> egui_kittest::Harness<'static, WordApp> {
    let app = WordApp::new(Session::new(wordcraft_doc::Document::from_text("Narrow")), Services::default());
    let mut h = crate::harness::builder().with_size(egui::vec2(width, 900.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    for _ in 0..4 {
        crate::harness::frame(&mut h);
    }
    h
}

#[test]
fn a_narrow_desktop_window_keeps_the_desktop_layout() {
    for width in [390.0, 560.0] {
        let mut h = harness(width);
        assert!(h.ctx.content_rect().width() < PHONE_WIDTH, "{width}: the window isn't phone-narrow");
        assert!(!wordcraft_ui_egui::narrow(&h.ctx), "{width}: a desktop window switched to the phone layout");
        h.state_mut().run("ui.backstage", json!({"value": true, "page": "options", "pane": "general"})).unwrap();
        for _ in 0..4 {
            crate::harness::frame(&mut h);
        }
        use egui_kittest::kittest::Queryable as _;
        assert!(h.query_by_label("Proofing").is_some(), "{width}: Options lost its pane list");
    }
}
