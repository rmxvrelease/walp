use ratatui::{
    self,
    style::{Styled, Stylize},
};

pub trait StyleIf {
    fn green_if(self, c: bool) -> Self;
    fn bold_if(self, c: bool) -> Self;
}

impl<T: Styled<Item = T>> StyleIf for T {
    fn green_if(self, c: bool) -> Self {
        match c {
            true => self.green(),
            false => self,
        }
    }

    fn bold_if(self, c: bool) -> Self {
        match c {
            true => self.bold(),
            false => self,
        }
    }
}
