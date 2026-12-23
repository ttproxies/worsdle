use iced::{
    Element, Fill, widget::{Text, column, container::{self, Container, success}, grid, row, text},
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
        Container::new(
            grid(vec![
                Element::new(text("text").style(text::danger)),
                Element::new(text("text").style(text::danger)),
                Element::new(text("text").style(text::danger)),
                Element::new(text("text").style(text::danger)),
            ])
            .width(200)
            .columns(2),
        )
        .style(container::rounded_box)
        .center(Fill)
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
