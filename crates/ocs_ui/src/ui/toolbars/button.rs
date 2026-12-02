//! A toolbar's buttons: a tool, a flyout's face, and how a tool's command
//! is run.

use std::collections::BTreeMap;

use iced::widget::{button, container, text};
use iced::{Element, Length};

use crate::modules::ModuleEvent;
use crate::ui::cui::{tool_icon, ButtonSize, CuiFile, Flyout, Image, Tool, ToolbarItem};
use crate::ui::kit::{flat_button_style, tooltip, TipPosition};
use crate::ui::message::Message;
use crate::ui::ribbon::RibbonMsg;
use crate::ui::style::toolbar_metrics as tm;

/// The message that runs `command` (a command line or a macro).
///
/// A command the ribbon knows runs as the ribbon's button does; another
/// line runs as a menu item does, a space separating the answers to its
/// prompts. A macro's leading `^C^C` (cancel) is dropped: starting a
/// command cancels the one running anyway.
pub fn run_message(id: &str, command: &str) -> Message {
    let mut line = command.trim();
    while let Some(rest) = line.strip_prefix("^C").or_else(|| line.strip_prefix("^c")) {
        line = rest.trim_start();
    }
    let line = line.trim().to_string();
    if crate::modules::registry::ribbon_commands().contains_key(&line.to_ascii_uppercase()) {
        Message::Ribbon(RibbonMsg::ToolClick {
            tool_id: id.to_string(),
            event: ModuleEvent::Command(line),
        })
    } else {
        Message::MenuCommand(line)
    }
}

/// A shipped title translated; a user's title as typed.
pub fn title(text: &str) -> String {
    crate::t!(text).into_owned()
}

/// The tool a flyout shows on its face: the last one picked from it, else
/// the target toolbar's first.
pub fn flyout_face<'a>(
    cui: &'a CuiFile,
    flyout: &Flyout,
    last: &BTreeMap<String, String>,
) -> Option<&'a Tool> {
    let tools: Vec<&Tool> = cui
        .toolbar(&flyout.target)?
        .items
        .iter()
        .filter_map(|item| match item {
            ToolbarItem::Tool(tool) => Some(tool),
            _ => None,
        })
        .collect();
    last.get(&flyout.id)
        .and_then(|id| tools.iter().find(|tool| &tool.id == id).copied())
        .or_else(|| tools.first().copied())
}

/// A tool's picture at `size`, or its first letters when it has none.
fn face(tool: &Tool, own: Option<&Image>, size: ButtonSize) -> Element<'static, Message> {
    let px = tm::icon(size);
    let bytes = match own {
        Some(Image::Builtin(name)) => crate::ui::icons::builtin_icon(name),
        Some(Image::File(_)) => None,
        None => tool_icon(tool),
    };
    match bytes {
        Some(bytes) => crate::ui::icons::tool(bytes, px),
        None => {
            let letters: String = title(&tool.title)
                .chars()
                .filter(|c| c.is_alphanumeric())
                .take(3)
                .collect();
            container(text(letters).size(px * 0.55))
                .center_x(Length::Fixed(px))
                .center_y(Length::Fixed(px))
                .into()
        }
    }
}

/// A square tool button that runs `tool`, its title as the tip.
pub fn tool_button(
    tool: &Tool,
    own: Option<&Image>,
    size: ButtonSize,
    tip: TipPosition,
) -> Element<'static, Message> {
    let side = tm::button(size);
    let btn = button(
        container(face(tool, own, size))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .padding(0)
    .width(Length::Fixed(side))
    .height(Length::Fixed(side))
    .on_press(run_message(&tool.id, &tool.command))
    .style(flat_button_style(false));
    tooltip(btn, title(&tool.title), tip)
}
