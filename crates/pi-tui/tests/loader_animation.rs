use std::sync::Arc;

use pi_tui::components::loader::{Loader, LoaderIndicatorOptions};
use pi_tui::event_loop::EventLoop;
use pi_tui::testing::VirtualTerminal;
use pi_tui::tui::{Tui, TuiOptions};

#[test]
fn disabling_animation_survives_indicator_changes_and_can_be_reenabled() {
    let event_loop = EventLoop::new_manual();
    let terminal = Arc::new(VirtualTerminal::new(40, 10));
    let tui = Tui::main_screen_with(
        terminal,
        TuiOptions {
            event_loop: Some(event_loop.clone()),
            ..Default::default()
        },
    );
    let loader = Loader::new(
        &tui,
        Arc::new(str::to_string),
        Arc::new(str::to_string),
        "working",
        None,
    );
    let first = loader.rendered_indicator();
    event_loop.advance_ms(80);
    assert_ne!(loader.rendered_indicator(), first);

    loader.set_animation_enabled(false);
    let frozen = loader.rendered_indicator();
    event_loop.advance_ms(1000);
    assert_eq!(loader.rendered_indicator(), frozen);

    loader.set_indicator(Some(LoaderIndicatorOptions {
        frames: Some(vec!["a".into(), "b".into()]),
        interval_ms: Some(10),
    }));
    assert_eq!(loader.rendered_indicator(), "a");
    event_loop.advance_ms(100);
    assert_eq!(loader.rendered_indicator(), "a");
    loader.set_message("still working");
    assert_eq!(loader.message(), "still working");

    loader.set_animation_enabled(true);
    event_loop.advance_ms(10);
    assert_eq!(loader.rendered_indicator(), "b");
    loader.stop();
}
