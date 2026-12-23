use iced::{
    {Fill, Element},
    widget::{column, container, container::success, row},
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
        container(column!["Top", row!["Left", "Right"].spacing(10), "Bottom"].spacing(10))
            .padding(10)
            .style(success)
            .center_x(Fill)
            .center_y(Fill)
            .into()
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
