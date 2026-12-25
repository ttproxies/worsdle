use iced::{
    Element, Fill, Subscription, Theme,
    alignment::Horizontal,
    keyboard::{self, Key, key::Named},
    widget::{
        column,
        container::{self, Container},
        grid, text,
    },
};

pub const GUESS_LETTERS: usize = 5;
pub const GUESSES: usize = 6;

#[derive(Default)]
pub struct Guess {
    pub current_guess: String,
    pub previous_guesses: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Keyboard(keyboard::Event),
    Notification,
}

// Logic affecting the state
impl Guess {
    // Update logic
    pub fn update(&mut self, message: Message) {
        let Message::Keyboard(event) = message else {
            return;
        };

        let keyboard::Event::KeyPressed { key, .. } = event else {
            return;
        };

        match key {
            Key::Character(key_str) => {
                if let Some(letter) = is_key_str_valid(key_str.to_string()) {
                    if self.current_guess.len() >= 5 {
                        return;
                    }

                    self.current_guess.push(letter.to_ascii_lowercase());
                    println!("{}", &self.current_guess);
                }
            }

            Key::Named(name) => {
                if let Named::Backspace = name {
                    if self.current_guess.len() == 0 {
                        return;
                    }

                    self.current_guess.pop();
                } else if let Named::Enter = name {
                    if !is_guess_valid(&self.current_guess) {
                        return;
                    }

                    self.previous_guesses.push(self.current_guess.clone());
                    self.current_guess.clear()
                }
            }

            Key::Unidentified => (),
        };
    }

    // View logic
    pub fn view(&self) -> Element<'_, Message> {
        let mut grid_cells = Vec::<Element<Message>>::with_capacity(GUESS_LETTERS * GUESSES);
        for guess in &self.previous_guesses {
            for letter in guess.chars() {
                grid_cells.push(create_grid_cell(letter));
            }
        }

        for letter in self.current_guess.chars() {
            grid_cells.push(create_grid_cell(letter));
        }

        grid_cells.resize_with(GUESS_LETTERS * GUESSES, || create_grid_cell(' '));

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

    pub fn theme(&self) -> Theme {
        Theme::CatppuccinFrappe
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().map(|event| Message::Keyboard(event))
    }
}

// Creates a new grid cell with the given letter.
pub fn create_grid_cell(letter: char) -> Element<'static, Message> {
    Container::new(text!("{letter}").size(40))
        .style(container::dark)
        .center(Fill)
        .padding(10)
        .into()
}

fn is_key_str_valid(key_str: String) -> Option<char> {
    if key_str.len() != 1 {
        return None;
    }
    let Some(letter) = key_str.chars().nth(0) else {
        return None;
    };
    if !letter.is_ascii_alphabetic() {
        return None;
    }

    Some(letter)
}

fn is_guess_valid(guess: &str) -> bool {
    if guess.len() != 5 {
        return false
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
}
