//! Center a component within a bounded content column.

use pi_tui::tui::{Component, ComponentRef, MouseEvent, MouseResult, dispatch_mouse_event};

pub struct ContentWidth {
    child: ComponentRef,
    max_width: usize,
}

impl ContentWidth {
    pub fn new(child: ComponentRef, max_width: usize) -> Self {
        Self { child, max_width }
    }
}

impl Component for ContentWidth {
    fn render(&self, width: usize) -> Vec<String> {
        let content_width = width.min(self.max_width);
        let left = " ".repeat((width - content_width) / 2);
        self.child
            .render(content_width)
            .into_iter()
            .map(|line| format!("{left}{line}"))
            .collect()
    }

    fn handle_mouse(&self, event: &MouseEvent) -> Option<MouseResult> {
        let width = (event.width.max(0) as usize).min(self.max_width) as i64;
        let left = (event.width - width) / 2;
        let x = event.x - left;
        if x < 0 || x >= width {
            return None;
        }
        dispatch_mouse_event(&self.child, &MouseEvent { x, width, ..*event })
    }

    fn invalidate(&self) {
        self.child.invalidate();
    }

    fn child_components(&self) -> Option<Vec<ComponentRef>> {
        Some(vec![self.child.clone()])
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use pi_tui::tui::{MouseButton, MouseEventType};

    use super::*;

    #[derive(Default)]
    struct MouseChild(Mutex<Option<MouseEvent>>);

    impl Component for MouseChild {
        fn render(&self, width: usize) -> Vec<String> {
            vec!["x".repeat(width)]
        }

        fn handle_mouse(&self, event: &MouseEvent) -> Option<MouseResult> {
            *self.0.lock().unwrap() = Some(*event);
            Some(MouseResult::handled())
        }
    }

    #[test]
    fn mouse_events_are_translated_and_margins_are_ignored() {
        let child = Arc::new(MouseChild::default());
        let component = ContentWidth::new(child.clone(), 20);
        let event = MouseEvent {
            kind: MouseEventType::Click,
            button: MouseButton::Left,
            x: 13,
            y: 2,
            screen_x: 13,
            screen_y: 2,
            width: 40,
            height: 5,
            shift: false,
            alt: false,
            ctrl: false,
            wheel_delta: None,
            click_count: Some(1),
        };
        let result = component.handle_mouse(&event).unwrap();
        let forwarded = child.0.lock().unwrap().unwrap();
        assert_eq!((forwarded.x, forwarded.width), (3, 20));
        assert_eq!(result.target.unwrap().origin_x, 10);
        assert!(
            component
                .handle_mouse(&MouseEvent { x: 9, ..event })
                .is_none()
        );
        assert!(
            component
                .handle_mouse(&MouseEvent { x: 30, ..event })
                .is_none()
        );
        assert_eq!(component.render(25), vec![format!("  {}", "x".repeat(20))]);
        assert_eq!(component.render(10), vec!["x".repeat(10)]);
    }
}
