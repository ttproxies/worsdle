use worsdle::*;

use iced::{
    Element, Fill, Subscription, Theme,
    alignment::Horizontal,
    keyboard,
    widget::{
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



