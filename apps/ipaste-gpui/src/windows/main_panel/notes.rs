use gpui::{AppContext, Context, Entity, Focusable, Subscription, Window};
use ipaste_core::store::ClipNameTarget;

use super::MainPanelWindow;
use crate::main_panel_state::{PanelCollection, PanelEvent};
use crate::text_input::{TextInputEvent, TextInputWindow};
use crate::views::main_panel::note::NoteAction;

pub(super) struct NoteEditor {
    pub target: ClipNameTarget,
    pub input: Entity<TextInputWindow>,
    pub saving: bool,
    pub error: Option<String>,
    restore_search: bool,
    _subscription: Subscription,
}

impl MainPanelWindow {
    pub(super) fn begin_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.note.is_some()
            || self.commands.is_none()
            || self.search_input.read(cx).is_composing()
        {
            return;
        }
        let Some(index) = self.state.selected_index() else {
            return;
        };
        let target = match self.state.selected_source() {
            Some(PanelCollection::History) => ClipNameTarget::from(&self.state.page.clips[index]),
            Some(PanelCollection::Category { .. }) => {
                let Some(item) = self.state.snapshot_at(index) else {
                    return;
                };
                ClipNameTarget::from(item)
            }
            None => return,
        };
        self.keep_selection_in_view();
        let restore_search = self
            .search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let input = cx.new(|cx| {
            let mut input = TextInputWindow::new_embedded(window, cx);
            input.set_text(target.display_name.as_deref().unwrap_or_default(), cx);
            input.set_placeholder(if self.is_zh() {
                "输入可搜索的备注"
            } else {
                "Enter a searchable note"
            });
            input
        });
        let subscription = cx.subscribe_in(&input, window, |panel, input, event, window, cx| {
            let live = input.read(cx);
            if !live.accepts_input(window) || live.is_composing() {
                return;
            }
            match event {
                TextInputEvent::Submitted(text) if text == live.text() => {
                    panel.note_action(NoteAction::Save, window, cx)
                }
                TextInputEvent::EscapePressed => panel.note_action(NoteAction::Cancel, window, cx),
                TextInputEvent::Changed(_)
                    if panel.note.as_mut().and_then(|n| n.error.take()).is_some() =>
                {
                    cx.notify()
                }
                _ => {}
            }
        });
        window.focus(&input.read(cx).focus_handle(cx));
        self.note = Some(NoteEditor {
            target,
            input,
            error: None,
            saving: false,
            restore_search,
            _subscription: subscription,
        });
        cx.notify();
    }

    fn close_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.note.take().is_some_and(|editor| editor.restore_search) {
            window.focus(&self.search_input.read(cx).focus_handle(cx));
        } else {
            window.focus(&self.panel_focus_handle);
        }
        cx.notify();
    }

    pub(super) fn note_action(
        &mut self,
        action: NoteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = &mut self.note else { return };
        if editor.saving {
            return;
        }
        if matches!(action, NoteAction::Cancel) {
            self.close_note(window, cx);
            return;
        }
        let input = editor.input.read(cx);
        if input.is_composing() {
            return;
        }
        let Some(commands) = &self.commands else {
            return;
        };
        let name = input.text().trim();
        if name == editor.target.display_name.as_deref().unwrap_or_default() {
            self.close_note(window, cx);
            return;
        }
        let cleared = name.is_empty();
        let task = commands.rename_clip(editor.target.clone(), name.to_owned());
        editor.saving = true;
        window.focus(&self.panel_focus_handle);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |panel, window, cx| {
                if let Err(err) = result {
                    if let Some(editor) = &mut panel.note {
                        editor.saving = false;
                        editor.error = Some(err.to_string());
                        window.focus(&editor.input.read(cx).focus_handle(cx));
                        cx.notify();
                    }
                    return;
                }
                panel.close_note(window, cx);
                let message = match (cleared, panel.is_zh()) {
                    (true, true) => "已清除备注",
                    (false, true) => "已保存备注",
                    (true, false) => "Note removed",
                    (false, false) => "Note saved",
                };
                panel.dispatch(PanelEvent::ActionToast(message.into()), cx);
                panel.dispatch_and_run(PanelEvent::Refresh, window, cx);
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::start_preview_context;
    use crate::windows::main_panel::PanelStartup;
    use gpui::{EntityInputHandler, TestAppContext};

    #[gpui::test]
    fn clip_note_ime_and_escape_preserve_focus_query_and_paste_body(cx: &mut TestAppContext) {
        cx.update(crate::bind_keys);
        let dir = tempfile::tempdir().unwrap();
        let app = start_preview_context(dir.path().to_owned()).unwrap();
        let commands = app.commands();
        commands.seed_demo_if_empty().recv().unwrap();
        let startup = PanelStartup::start(commands.clone());
        commands.settings().recv().unwrap();
        let (view, win) = cx.add_window_view(|w, cx| {
            MainPanelWindow::from_startup(Some(startup), false, None, None, None, w, cx)
        });
        let before = commands.snapshot().recv().unwrap().page;
        let original = &before.clips[0];
        win.simulate_keystrokes("f2");
        let field = win.read(|a| view.read(a).note.as_ref().unwrap().input.clone());
        win.update(|w, cx| {
            field.update(cx, |input, cx| {
                assert_eq!(input.text(), original.display_name.as_deref().unwrap());
                input.replace_and_mark_text_in_range(None, "候选词", None, w, cx);
            })
        });
        win.simulate_keystrokes("enter escape");
        win.read(|a| {
            let editor = view.read(a).note.as_ref().unwrap();
            assert!(!editor.saving);
            assert!(!field.read(a).is_composing());
            assert_eq!(
                field.read(a).text(),
                original.display_name.as_deref().unwrap()
            );
        });
        win.simulate_keystrokes("escape");
        win.update(|w, cx| {
            let panel = view.read(cx);
            assert!(panel.note.is_none());
            assert!(panel.search_input.read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(panel.state.search_text, "");
            let paste = panel
                .build_paste_request(&original.id, PanelCollection::History)
                .unwrap();
            assert_eq!(paste.text, original.text);
        });
        assert_eq!(commands.snapshot().recv().unwrap().page, before);
    }
}
