use worsdle::*;
use iced;

fn main() -> iced::Result {
    iced::application(Guess::default, Guess::update, Guess::view)
        .theme(Guess::theme)
        .subscription(Guess::subscription)
        .run()
}



