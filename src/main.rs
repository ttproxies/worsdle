const GUESS_LETTERS: usize = 5;
const GUESSES: usize = 6;

use iced::{
    Color, Element, Fill, Length::Shrink, border::color, widget::{
        Text, column,
        container::{self, Container, success},
        grid, row, text,
    },
};

// View logic
fn main() -> iced::Result {
    iced::run(Counter::update, Counter::view)
}

// State logic
#[derive(Default)]
struct Counter {
    count: i64,
}

// Update logic
impl Counter {
    fn update(&mut self, message: Message) {
        self.count += match message {
            Message::Decrement => -1, // or curly braces then statements
            Message::Increment => 1,
        };
    }

    fn view(&self) -> Element<'_, Message> {
        let mut grid_cells = Vec::<Element<Message>>::with_capacity(GUESS_LETTERS * GUESSES);
        grid_cells.resize_with(GUESS_LETTERS * GUESSES, || {
            Element::new(
                Container::new(text("hi").size(40))
                    .style(container::rounded_box)
                    .center(Fill)
                    .padding(10)
            )
        });

        <Container<'_, Message> as Into<Element<'_, Message>>>::into(Container::new(
            
            grid(grid_cells)
                .columns(GUESS_LETTERS)
                .spacing(10)
                .width(600)
        )
        .style(container::bordered_box)
        .center(Fill))
        .explain(Color {r: 10.0, g: 10.0, b: 10.0, a: 0.9})
    }
}

// Message logic
#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Decrement,
}

#[cfg(test)]
mod tests {
    use super::*;
}
