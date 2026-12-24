const GUESS_LETTERS: usize = 5;
const GUESSES: usize = 6;

use iced::{
    Element, Fill, Theme,
    alignment::Horizontal,
    widget::{
        column,
        container::{self, Container},
        grid, text,
    },
};

fn main() -> iced::Result {
    iced::application(Counter::default, Counter::update, Counter::view)
        .theme(Counter::theme)
        .run()
}

// State logic
#[derive(Default)]
struct Counter {
    count: i64,
}

// Logic affecting the state
impl Counter {

    // Update logic
    fn update(&mut self, message: Message) {
        self.count += match message {
            Message::Decrement => -1, // or curly braces then statements
            Message::Increment => 1,
        };
    }

    // View logic
    fn view(&self) -> Element<'_, Message> {
        let mut grid_cells = Vec::<Element<Message>>::with_capacity(GUESS_LETTERS * GUESSES);
        grid_cells.resize_with(GUESS_LETTERS * GUESSES, || {
            Container::new(text("").size(40))
                .style(container::dark)
                .center(Fill)
                .padding(10)
                .into()
        });

        // Must specify path for explain
        <Container<'_, Message> as Into<Element<'_, Message>>>::into(
            Container::new(
                column![
                    text("worsdle").size(75), // Could use width and then center, that'd basically be analogous to text-align center if it weren't block-level
                    grid(grid_cells).columns(GUESS_LETTERS).spacing(10)
                ]
                .align_x(Horizontal::Center)
                .spacing(30)
                .width(600),
            )
            .style(container::bordered_box)
            .center(Fill), // Can't use width here cus of this
        )
        // .explain(Color {
        //     r: 10.0,
        //     g: 10.0,
        //     b: 10.0,
        //     a: 0.9,
        // })
    }

    fn theme(&self) -> Theme {
        Theme::CatppuccinFrappe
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
