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

const TEST_CORRECT_WORD: &str = "queer";

#[derive(Default)]
pub struct Guess {
    pub current_guess: String,
    pub previous_guesses: Vec<Vec<(char, LetterCorrectness)>>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Keyboard(keyboard::Event),
    Notification,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LetterCorrectness {
    LetterExact,
    LetterContains,
    LetterBlank,
}

#[derive(Debug, PartialEq)]
enum LetterError {
    InvalidLetterLengthErr,
    NonAsciiLetterErr,
    MissingLetterErr,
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
                if let Ok(letter) = validate_key_str(key_str.to_string()) {
                    if self.current_guess.len() >= GUESS_LETTERS {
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

                    if let Ok(guess_correction) = correct_guess(&self.current_guess) {
                        self.previous_guesses.push(zip_guess_with_correction(
                            &self.current_guess,
                            guess_correction,
                        ));
                        self.current_guess.clear();
                    }
                }
            }

            Key::Unidentified => (),
        };
    }

    // View logic
    pub fn view(&self) -> Element<'_, Message> {
        let mut grid_cells = Vec::<Element<Message>>::with_capacity(GUESS_LETTERS * GUESSES);
        for guess in &self.previous_guesses {
            for (letter, correctness) in guess {
                grid_cells.push(create_grid_cell(*letter));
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
        Theme::Light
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

fn validate_key_str(key_str: String) -> Result<char, LetterError> {
    if key_str.len() != 1 {
        return Err(LetterError::InvalidLetterLengthErr);
    }
    let letter = key_str
        .chars()
        .nth(0)
        .ok_or(LetterError::MissingLetterErr)?;
    if !letter.is_ascii_alphabetic() {
        return Err(LetterError::NonAsciiLetterErr);
    }

    Ok(letter)
}

fn is_guess_valid(guess: &String) -> bool {
    if guess.len() != GUESS_LETTERS {
        return false;
    }

    true
}

fn correct_guess(guess: &String) -> Result<[LetterCorrectness; GUESS_LETTERS], LetterError> {
    let mut correction = [LetterCorrectness::LetterBlank; GUESS_LETTERS];

    let mut remaining_letters = TEST_CORRECT_WORD.chars().collect::<Vec<char>>();

    // Check for exact matches and exclude them from further checks
    for i in 0..GUESS_LETTERS {
        let current_letter = guess.chars().nth(i).ok_or(LetterError::MissingLetterErr)?;
        if guess.chars().nth(i) == TEST_CORRECT_WORD.chars().nth(i) {
            correction[i] = LetterCorrectness::LetterExact;
            remaining_letters.remove(
                remaining_letters
                    .iter()
                    .position(|t| *t == current_letter)
                    .unwrap(),
            );
        } else if remaining_letters.contains(&current_letter) {
            correction[i] = LetterCorrectness::LetterContains;
            remaining_letters.remove(
                remaining_letters
                    .iter()
                    .position(|t| *t == current_letter)
                    .unwrap(),
            );
        }
    }

    println!("{correction:?}");
    Ok(correction)
}

fn zip_guess_with_correction(
    guess: &String,
    correction: [LetterCorrectness; GUESS_LETTERS],
) -> Vec<(char, LetterCorrectness)> {
    guess.clone().chars().zip(correction).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_key_str() {
        let key_str = String::from("as");
        assert_eq!(
            validate_key_str(key_str),
            Err(LetterError::InvalidLetterLengthErr)
        );

        let key_str = String::from("-");
        assert_eq!(
            validate_key_str(key_str),
            Err(LetterError::NonAsciiLetterErr)
        );

        let key_str = String::from("a");
        assert_eq!(validate_key_str(key_str), Ok('a'));
    }

    #[test]
    fn test_is_guess_valid() {
        let guess = String::from("very");
        assert!(!is_guess_valid(&guess));

        let guess = String::from("guess");
        assert!(is_guess_valid(&guess));
    }

    #[test]
    fn test_correct_guess() {
        let guess = String::from("queer");
        assert_eq!(
            correct_guess(&guess),
            Ok([LetterCorrectness::LetterExact; 5])
        );

        let guess = String::from("sweet");
        assert_eq!(
            correct_guess(&guess),
            Ok([
                LetterCorrectness::LetterBlank,
                LetterCorrectness::LetterBlank,
                LetterCorrectness::LetterExact,
                LetterCorrectness::LetterExact,
                LetterCorrectness::LetterBlank
            ])
        );

        let guess = String::from("eerie");
        assert_eq!(
            correct_guess(&guess),
            Ok([
                LetterCorrectness::LetterContains,
                LetterCorrectness::LetterContains,
                LetterCorrectness::LetterContains,
                LetterCorrectness::LetterBlank,
                LetterCorrectness::LetterBlank
            ])
        );

        let guess = String::from("erere");
        assert_eq!(
            correct_guess(&guess),
            Ok([
                LetterCorrectness::LetterContains,
                LetterCorrectness::LetterContains,
                LetterCorrectness::LetterExact,
                LetterCorrectness::LetterBlank,
                LetterCorrectness::LetterBlank
            ])
        );

        let guess = String::from("easd");
        assert_eq!(correct_guess(&guess), Err(LetterError::MissingLetterErr));
    }

    #[test]
    fn test_zip_guess_with_correction() {
        let guess = String::from("quirk");
        let correction = correct_guess(&guess).unwrap(); // The test should fail if this panics

        assert_eq!(
            zip_guess_with_correction(&guess, correction),
            vec![
                ('q', LetterCorrectness::LetterExact),
                ('u', LetterCorrectness::LetterExact),
                ('i', LetterCorrectness::LetterBlank),
                ('r', LetterCorrectness::LetterContains),
                ('k', LetterCorrectness::LetterBlank)
            ]
        );
    }
}
