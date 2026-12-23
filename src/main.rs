use iced::widget::{Column, button, column, text};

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

    fn view(&self) -> Column<Message> {
        column![
            button("+").on_press(Message::Increment),
            text(self.count).size(50),
            button("-").on_press(Message::Decrement),
        ]
    }
}

// Message logic
#[derive(Clone, Copy)]
enum Message {
    Increment,
    Decrement,
}

#[cfg(test)]
mod tests {
    use super::*;
}
