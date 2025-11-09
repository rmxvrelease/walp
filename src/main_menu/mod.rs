use crate::utils::AsStrErr;
use crate::{ui::utils::StyleIf, utils::PrefixStrErr};
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Direction, Layout},
    prelude::{Buffer, Rect},
    restore,
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

/// Represents the selected option within the main_menu screen.
pub enum MenuSelection {
    CreateSchedule,
    EditSchedule,
    RemoveSchedule,
    SelectSchedule,
}

impl MenuSelection {
    fn from_i16(v: i16) -> Result<Self, String> {
        match v {
            0 => Ok(Self::CreateSchedule),
            1 => Ok(Self::EditSchedule),
            2 => Ok(Self::RemoveSchedule),
            3 => Ok(Self::SelectSchedule),
            _ => Err(format!("unknown menu selected option: {}", v)),
        }
    }
}

pub struct HomePage {
    exit: bool,
    selection: i16,
}

impl Default for HomePage {
    fn default() -> Self {
        Self {
            exit: Default::default(),
            selection: 0,
        }
    }
}

impl Widget for &HomePage {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let rounded_block = Block::bordered()
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::new().bold());

        let main_block = rounded_block
            .clone()
            .title(Line::from("Walp").centered().green())
            .padding(ratatui::widgets::Padding::horizontal(5));

        let main_block_layout = Layout::new(
            Direction::Vertical,
            [
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
            ],
        )
        .spacing(1)
        .split(main_block.inner(area));

        let opt_new_schedule = Paragraph::new("new schedule")
            .block(rounded_block.clone().green_if(self.selection == 0))
            .centered();
        let opt_edit_schedule = Paragraph::new("edit schedule")
            .block(rounded_block.clone().green_if(self.selection == 1))
            .centered();
        let opt_remove_schedule = Paragraph::new("remove schedule")
            .block(rounded_block.clone().green_if(self.selection == 2))
            .centered();
        let opt_set_schedule = Paragraph::new("set schedule")
            .block(rounded_block.clone().green_if(self.selection == 3))
            .centered();

        main_block.render(area, buf);
        opt_new_schedule.render(main_block_layout[0], buf);
        opt_edit_schedule.render(main_block_layout[1], buf);
        opt_remove_schedule.render(main_block_layout[2], buf);
        opt_set_schedule.render(main_block_layout[3], buf);
    }
}

impl HomePage {
    pub fn init() -> Result<MenuSelection, String> {
        let mut menu = Self::default();
        menu.run()?;
        return Ok(MenuSelection::from_i16(menu.selection)?);
    }

    fn run(&mut self) -> Result<(), String> {
        let mut term = ratatui::init();
        while !self.exit {
            self.draw(&mut term).add_err_prefix("Draw ui err:")?;
            self.handle_events().add_err_prefix("Event handle err:")?;
        }
        Ok(restore())
    }

    fn draw(&mut self, term: &mut DefaultTerminal) -> Result<(), String> {
        term.draw(|frame| self.render(frame.area(), frame.buffer_mut()))
            .as_str_err()?;
        Ok(())
    }

    fn handle_events(&mut self) -> Result<(), String> {
        match event::read().as_str_err()? {
            Event::Key(KeyEvent {
                code: KeyCode::Enter,
                ..
            }) => self.exit = true,
            Event::Key(KeyEvent {
                code: KeyCode::Char('k'),
                ..
            }) => self.selection = (self.selection - 1).clamp(0, 3),
            Event::Key(KeyEvent {
                code: KeyCode::Char('j'),
                ..
            }) => self.selection = (self.selection + 1).clamp(0, 3),
            _ => {}
        }
        Ok(())
    }
}
