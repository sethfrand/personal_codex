use crate::bottom_pane::TextArea;
use crate::bottom_pane::TextAreaState;
use crate::onboarding::onboarding_screen::KeyboardHandler;
use crate::onboarding::onboarding_screen::StepStateProvider;
use crate::tui::FrameRequester;
use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;
use crossterm::event::KeyEventKind;
use crossterm::event::KeyModifiers;
use ratatui::buffer::Buffer;
use ratatui::layout::Constraint;
use ratatui::layout::Layout;
use ratatui::layout::Rect;
use ratatui::prelude::Widget;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Block;
use ratatui::widgets::BorderType;
use ratatui::widgets::Borders;
use ratatui::widgets::Paragraph;
use ratatui::widgets::StatefulWidgetRef;
use ratatui::widgets::WidgetRef;
use ratatui::widgets::Wrap;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use super::onboarding_screen::StepState;

pub(crate) struct AgentsInstructionsWidget {
    request_frame: FrameRequester,
    textarea: TextArea,
    textarea_state: RefCell<TextAreaState>,
    target_path: PathBuf,
    error: Option<String>,
    state: StepState,
}

impl AgentsInstructionsWidget {
    pub(crate) fn new(target_path: PathBuf, request_frame: FrameRequester) -> Self {
        Self {
            request_frame,
            textarea: TextArea::new(),
            textarea_state: RefCell::new(TextAreaState::default()),
            target_path,
            error: None,
            state: StepState::InProgress,
        }
    }

    fn try_save(&mut self) {
        let trimmed = self.textarea.text().trim();
        if trimmed.is_empty() {
            self.error = Some("AGENTS.md cannot be empty.".to_string());
            return;
        }
        if self.target_path.exists() {
            self.error = Some("AGENTS.md already exists here.".to_string());
            return;
        }
        if let Err(err) = fs::write(&self.target_path, self.textarea.text()) {
            self.error = Some(format!("Failed to write AGENTS.md: {err}"));
            return;
        }
        self.error = None;
        self.state = StepState::Complete;
    }

    pub(crate) fn cursor_pos(&self, area: Rect) -> Option<(u16, u16)> {
        let block = Block::default()
            .title("AGENTS.md instructions")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded);
        let inner = block.inner(area);
        let state = *self.textarea_state.borrow();
        self.textarea.cursor_pos_with_state(inner, state)
    }
}

impl KeyboardHandler for AgentsInstructionsWidget {
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.kind != KeyEventKind::Press {
            return;
        }
        let is_ctrl_save = key_event.code == KeyCode::Char('s')
            && key_event.modifiers.contains(KeyModifiers::CONTROL);
        let is_ctrl_enter =
            key_event.code == KeyCode::Enter && key_event.modifiers.contains(KeyModifiers::CONTROL);
        if is_ctrl_save || is_ctrl_enter {
            self.try_save();
            self.request_frame.schedule_frame();
            return;
        }
        self.textarea.input(key_event);
        self.request_frame.schedule_frame();
    }

    fn handle_paste(&mut self, pasted: String) {
        if pasted.is_empty() {
            return;
        }
        self.textarea.insert_str(&pasted);
        self.request_frame.schedule_frame();
    }
}

impl StepStateProvider for AgentsInstructionsWidget {
    fn get_step_state(&self) -> StepState {
        self.state
    }
}

impl WidgetRef for &AgentsInstructionsWidget {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(5),
        ])
        .split(area);

        let prompt = vec![
            Line::from(vec![
                "Write your ".into(),
                "AGENTS.md".bold(),
                " instructions below.".into(),
            ]),
            Line::from("Press Ctrl+S to save and continue."),
        ];
        Paragraph::new(prompt)
            .wrap(Wrap { trim: true })
            .render(chunks[0], buf);

        let error_line = if let Some(error) = &self.error {
            Line::from(error.as_str()).red()
        } else {
            Line::from(" ")
        };
        Paragraph::new(vec![error_line]).render(chunks[1], buf);

        let block = Block::default()
            .title("AGENTS.md instructions")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded);
        let inner = block.inner(chunks[2]);
        block.render(chunks[2], buf);
        StatefulWidgetRef::render_ref(
            &(&self.textarea),
            inner,
            buf,
            &mut self.textarea_state.borrow_mut(),
        );
    }
}
