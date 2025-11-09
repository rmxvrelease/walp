use ratatui::{
    DefaultTerminal,
    prelude::{self, Buffer},
    widgets::Widget,
};

pub struct SetSchedulePage {
    exit: bool,
}

impl Widget for &SetSchedulePage {
    fn render(self, _area: prelude::Rect, _buf: &mut Buffer)
    where
        Self: Sized,
    {
        todo!();
    }
}

impl Default for SetSchedulePage {
    fn default() -> Self {
        Self {
            exit: Default::default(),
        }
    }
}

impl SetSchedulePage {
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
        }
        todo!();
    }

    pub fn handle_events(&mut self) -> Result<(), String> {
        todo!();
    }

    pub fn draw(&mut self, _term: &mut DefaultTerminal) -> Result<(), String> {
        todo!();
    }
}
