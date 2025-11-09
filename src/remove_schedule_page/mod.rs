use ratatui::{DefaultTerminal, widgets::Widget};

pub struct RemoveSchedulePage {
    exit: bool,
}

impl Widget for &RemoveSchedulePage {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}

impl Default for RemoveSchedulePage {
    fn default() -> Self {
        Self {
            exit: Default::default(),
        }
    }
}

impl RemoveSchedulePage {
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
