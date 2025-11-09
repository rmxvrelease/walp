use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::Stylize,
    symbols::border::DOUBLE,
    text::Line,
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::ui::utils::StyleIf;

pub(crate) mod utils;

pub struct AddPeriodForm {
    pub start: String,
    pub end: String,
    pub src: String,
    pub curr_selection: PFormSel,
}

#[derive(Clone)]
pub enum PFormSel {
    Start,
    End,
    Src,
    FileManager,
    Enter,
}

impl AddPeriodForm {
    pub fn insert_into(&mut self, field: &PFormSel, key: KeyCode) {
        match key {
            KeyCode::Char(c) => match field {
                PFormSel::Start => self.start.push(c),
                PFormSel::End => self.end.push(c),
                PFormSel::Src => self.src.push(c),
                PFormSel::FileManager => {}
                PFormSel::Enter => {}
            },
            KeyCode::Backspace => match field {
                PFormSel::Start => {
                    self.start.pop();
                }
                PFormSel::End => {
                    self.end.pop();
                }
                PFormSel::Src => {
                    self.src.pop();
                }
                PFormSel::FileManager => {}
                PFormSel::Enter => {}
            },
            _ => {
                todo!(
                    "parameter passed to insert_into funcion
                     of AddPeriodForm received something different
                     form a character or a backspace"
                )
            }
        };
    }
}

impl Default for AddPeriodForm {
    fn default() -> Self {
        Self {
            start: Default::default(),
            end: Default::default(),
            src: Default::default(),
            curr_selection: PFormSel::Start,
        }
    }
}

impl Widget for &AddPeriodForm {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let rounded_block = Block::bordered().border_type(BorderType::Rounded);

        let form_block = rounded_block
            .clone()
            .title(Line::from("new schedule".bold()).centered());

        let internal_layout = Layout::new(
            Direction::Vertical,
            [
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ],
        )
        .split(form_block.inner(area));

        let src_layout = Layout::new(
            Direction::Horizontal,
            [Constraint::Fill(1), Constraint::Length(14)],
        )
        .split(internal_layout[2]);

        form_block.render(area, buf);
        let start_field = rounded_block
            .clone()
            .title("start: <s> ".bold())
            .green_if(matches!(self.curr_selection, PFormSel::Start));
        let end_field = rounded_block
            .clone()
            .title("end: <e> ".bold())
            .green_if(matches!(self.curr_selection, PFormSel::End));
        let src_field = rounded_block
            .clone()
            .title("src: <r> ".bold())
            .green_if(matches!(self.curr_selection, PFormSel::Src));
        let file_manager_field = rounded_block
            .clone()
            .title("<f> ".bold())
            .green_if(matches!(self.curr_selection, PFormSel::FileManager));
        let enter_field = Block::bordered()
            .border_set(DOUBLE)
            .green_if(matches!(self.curr_selection, PFormSel::Enter));

        Paragraph::new(self.start.clone()).render(start_field.inner(internal_layout[0]), buf);
        Paragraph::new(self.end.clone()).render(end_field.inner(internal_layout[1]), buf);
        Paragraph::new(self.src.clone()).render(src_field.inner(internal_layout[2]), buf);
        Paragraph::new("file menager")
            .centered()
            .bold()
            .render(file_manager_field.inner(src_layout[1]), buf);
        Paragraph::new("enter")
            .centered()
            .bold()
            .render(enter_field.inner(internal_layout[3]), buf);

        start_field.render(internal_layout[0], buf);
        end_field.render(internal_layout[1], buf);
        src_field.render(src_layout[0], buf);
        file_manager_field.render(src_layout[1], buf);
        enter_field.render(internal_layout[3], buf);
    }
}

pub struct PeriodBar {}

impl Default for PeriodBar {
    fn default() -> Self {
        Self {}
    }
}

impl Widget for &PeriodBar {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        Paragraph::new("time bar").render(area, buf);
    }
}
