const GUESS_LETTERS: usize = 5;
const GUESSES: usize = 6;

use iced::{
    Element, Fill, Subscription, Theme, alignment::Horizontal, keyboard::{self, key}, widget::{
        column,
        container::{self, Container},
        grid, text,
    },
};

fn main() -> iced::Result {
    iced::application(Guess::default, Guess::update, Guess::view)
        .theme(Guess::theme)
        .subscription(Guess::subscription)
        .run()
}

// State logic
#[derive(Default)]
struct Guess {
    current_guess: String,
    previous_guesses: Vec<String>
}

// Logic affecting the state
impl Guess {
    // Update logic
    fn update(&mut self, message: Message) {
        match message {
            Message::KeyboardEvent(event) => {
                if let keyboard::Event::KeyPressed { key, .. } = event {
                    
                } 
            }
        }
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
        //     color!(10, 10, 128)
        // })
    }

    fn theme(&self) -> Theme {
        Theme::CatppuccinFrappe
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().map(|event| Message::KeyboardEvent(event))
    }
}

// Message logic
#[derive(Debug, Clone)]
enum Message {
    KeyboardEvent(keyboard::Event)
}

#[cfg(test)]
mod tests {
    use super::*;
}
