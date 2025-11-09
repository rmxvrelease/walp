use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Layout},
    prelude,
    widgets::{Block, BorderType, Padding, Widget},
};

use crate::{
    ui::{AddPeriodForm, PFormSel, PeriodBar},
    utils::AsStrErr,
};

/// # CSPageMode:
/// - **stands for:** Create Schedule Page Selection
enum CSPageSel {
    PeriodForm(PFormSel),
}

impl CSPageSel {
    fn next(&self) -> Self {
        match self {
            CSPageSel::PeriodForm(add_period_form_selection) => match add_period_form_selection {
                PFormSel::Start => CSPageSel::PeriodForm(PFormSel::End),
                PFormSel::End => CSPageSel::PeriodForm(PFormSel::Src),
                PFormSel::Src => CSPageSel::PeriodForm(PFormSel::Enter),
                PFormSel::FileManager => CSPageSel::PeriodForm(PFormSel::Enter),
                PFormSel::Enter => CSPageSel::PeriodForm(PFormSel::Start),
            },
        }
    }

    fn prev(&self) -> Self {
        match self {
            CSPageSel::PeriodForm(add_period_form_selection) => match add_period_form_selection {
                PFormSel::Start => CSPageSel::PeriodForm(PFormSel::Start),
                PFormSel::End => CSPageSel::PeriodForm(PFormSel::Start),
                PFormSel::Src => CSPageSel::PeriodForm(PFormSel::End),
                PFormSel::FileManager => CSPageSel::PeriodForm(PFormSel::Start),
                PFormSel::Enter => CSPageSel::PeriodForm(PFormSel::Src),
            },
        }
    }
}

impl Default for CSPageSel {
    fn default() -> Self {
        Self::PeriodForm(PFormSel::Start)
    }
}

/// # CSPageMode:
/// - **stands for:** Create Schedule Page Mode
enum CSPageMode {
    Insert,
    Normal,
}

impl Default for CSPageMode {
    fn default() -> Self {
        Self::Normal
    }
}

/// # CSPageMode:
/// - **stands for:** Create Schedule Page
pub struct CSPage {
    exit: bool,
    period_form: AddPeriodForm,
    period_bar: PeriodBar,
    curr_selection: CSPageSel,
    curr_mode: CSPageMode,
}

impl Widget for &CSPage {
    fn render(self, area: prelude::Rect, buf: &mut prelude::Buffer)
    where
        Self: Sized,
    {
        let rounded_block = Block::bordered()
            .padding(Padding::horizontal(3))
            .border_type(BorderType::Rounded);

        let main_block = rounded_block.clone();
        let main_layout = Layout::new(
            prelude::Direction::Vertical,
            [
                Constraint::Percentage(50),
                Constraint::Min(0),
                Constraint::Length(14),
                Constraint::Length(1),
            ],
        )
        .split(main_block.inner(area));

        main_block.render(area, buf);
        self.period_bar.render(main_layout[0], buf);
        self.period_form.render(main_layout[2], buf);
    }
}

impl Default for CSPage {
    fn default() -> Self {
        Self {
            exit: Default::default(),
            period_form: Default::default(),
            period_bar: Default::default(),
            curr_selection: Default::default(),
            curr_mode: Default::default(),
        }
    }
}

impl CSPage {
    pub fn init() -> Result<(), String> {
        let mut page = Self::default();
        page.run()?;
        ratatui::restore();
        Ok(())
    }

    pub fn run(&mut self) -> Result<(), String> {
        let mut term = ratatui::init();
        while !self.exit {
            self.draw(&mut term)?;
            self.handle_events()?;
            self.sync_selections();
        }
        todo!();
    }

    pub fn sync_selections(&mut self) {
        match &self.curr_selection {
            CSPageSel::PeriodForm(pform_sel) => self.period_form.curr_selection = pform_sel.clone(),
        }
    }

    pub fn handle_events(&mut self) -> Result<(), String> {
        match event::read().as_str_err()? {
            Event::Key(KeyEvent { code, .. }) => match code {
                KeyCode::Esc => self.curr_mode = CSPageMode::Normal,
                KeyCode::Enter => {
                    if matches!(self.curr_selection, CSPageSel::PeriodForm(PFormSel::Enter)) {
                        self.exit = true;
                    } else {
                        self.curr_selection = self.curr_selection.next();
                    }
                }
                KeyCode::Char('j') if matches!(self.curr_mode, CSPageMode::Normal) => {
                    self.curr_selection = self.curr_selection.next();
                }
                KeyCode::Char('k') if matches!(self.curr_mode, CSPageMode::Normal) => {
                    self.curr_selection = self.curr_selection.prev();
                }
                KeyCode::Char('i') if matches!(self.curr_mode, CSPageMode::Normal) => {
                    self.curr_mode = CSPageMode::Insert;
                }
                KeyCode::Char(_) | KeyCode::Backspace
                    if matches!(self.curr_mode, CSPageMode::Insert) =>
                {
                    match &self.curr_selection {
                        CSPageSel::PeriodForm(add_period_form_selection) => self
                            .period_form
                            .insert_into(&add_period_form_selection, code),
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    pub fn draw(&mut self, term: &mut DefaultTerminal) -> Result<(), String> {
        term.draw(|frame| self.render(frame.area(), frame.buffer_mut()))
            .as_str_err()?;
        Ok(())
    }
}
