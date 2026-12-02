//! The command list: commands found by name, each with its icon. A click
//! adds the command after the picked item; dragged onto a toolbar or an
//! item in the tree, it goes there. F3 and Shift+F3 step through the
//! matches.

use iced::widget::{column, container, mouse_area, row, scrollable, text, text_input};
use iced::{Element, Length};

use super::{msg, Ctx, Msg};
use crate::ui::message::Message;
use crate::ui::style::common::muted_style;
use crate::ui::style::form::field_style;
use crate::ui::style::kit_metrics as km;

/// Most rows the list shows.
pub const MAX_ROWS: usize = 200;
/// The list's height.
const LIST_H: f32 = 160.0;

/// The step through `count` matches from `hit`: forward, or back.
pub fn step(hit: usize, count: usize, forward: bool) -> usize {
    if count == 0 {
        0
    } else if forward {
        (hit + 1) % count
    } else {
        (hit + count - 1) % count
    }
}

pub fn view<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let search = text_input(&crate::tr!("cui", "search"), &state.search)
        .on_input(|s| msg(Msg::Search(s)))
        .size(12)
        .padding([2, 6])
        .style(field_style);
    let mut rows: Vec<Element<'a, Message>> = Vec::new();
    for (k, command) in ctx.commands.iter().take(MAX_ROWS).enumerate() {
        let bytes = crate::modules::registry::command_icon(command)
            .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon);
        let icon: Element<'a, Message> = crate::ui::icons::tool(bytes, km::ROW_ICON);
        let current = k == state.hit;
        let line = container(
            row![icon, text(command.clone()).size(12)]
                .spacing(6)
                .align_y(iced::Center),
        )
        .padding([1, 4])
        .width(Length::Fill)
        .style(move |theme: &iced::Theme| iced::widget::container::Style {
            background: current
                .then(|| iced::Background::Color(crate::ui::style::chrome::hover(theme))),
            ..Default::default()
        });
        rows.push(
            mouse_area(line)
                .on_press(msg(Msg::DragCommand(command.clone())))
                .on_release(msg(Msg::AddCommand(command.clone())))
                .interaction(iced::mouse::Interaction::Grab)
                .into(),
        );
    }
    let list: Element<'a, Message> = if rows.is_empty() {
        container(
            text(crate::tr!("cui", "search-hint"))
                .size(12)
                .style(muted_style),
        )
        .padding(6)
        .into()
    } else {
        scrollable(column(rows))
            .height(Length::Fixed(LIST_H))
            .into()
    };
    column![search, list].spacing(4).into()
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn f3_steps_round_the_matches() {
        assert_eq!(step(0, 3, true), 1);
        assert_eq!(step(2, 3, true), 0);
        assert_eq!(step(0, 3, false), 2);
        assert_eq!(step(5, 0, true), 0);
    }
}
