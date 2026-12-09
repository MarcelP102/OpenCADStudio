//! Status-bar customization and layout-list menu entries.

use iced::Element;

use crate::ui::message::Message;
use crate::t;
use crate::ui::statusbar::status_menu::Entry;
use crate::ui::statusbar::statusbar_config::{StatusBarConfig, StatusPill};
use crate::ui::messages::LayoutMsg;
use crate::ui::messages::StatusBarMsg;

pub fn customization_entries(config: &StatusBarConfig) -> Vec<Entry<'static>> {
    StatusPill::ALL
        .iter()
        .map(|&pill| {
            Entry::stay(menu_row(
                t!(pill.label()),
                config.is_visible(pill),
                Message::StatusBar(StatusBarMsg::ToggleStatusPill(pill)),
            ))
        })
        .collect()
}

/// The Workspace Switching gear's menu: the workspaces, the current one
/// marked; Save Current As…, Workspace Settings…, Customize…; and whether
/// the bar shows the workspace's name.
pub fn workspace_entries<'a>(
    workspaces: &[crate::ui::cui::SwitchItem],
    current: &str,
    label_shown: bool,
) -> Vec<Entry<'a>> {
    use crate::ui::kit::menu::{entry, Item, Mark};
    let mut out: Vec<Entry<'a>> = workspaces
        .iter()
        .map(|ws| {
            if ws.is_separator() {
                return Entry::stay(entry(Item::Separator));
            }
            let row = Item::new(
                ws.title.clone(),
                Message::MenuCommand(format!("WSCURRENT {}", ws.name)),
            )
            .mark(Mark::Radio(ws.name.eq_ignore_ascii_case(current)));
            let row = if ws.description.is_empty() {
                row
            } else {
                row.tip(ws.description.clone())
            };
            Entry::close(entry(row))
        })
        .collect();
    out.push(Entry::stay(entry(Item::Separator)));
    for (label, command) in crate::ui::ribbon::workspace_actions() {
        out.push(Entry::close(entry(Item::new(
            format!("{label}\u{2026}"),
            Message::MenuCommand(command.to_string()),
        ))));
    }
    out.push(Entry::stay(entry(Item::Separator)));
    out.push(Entry::stay(entry(
        Item::new(
            crate::tr!("toolbar", "workspace-show-label"),
            Message::StatusBar(StatusBarMsg::ToggleWorkspaceLabel),
        )
        .mark(Mark::Check(label_shown)),
    )));
    out
}

pub fn layout_entries<'a>(layouts: &[String], current: &str) -> Vec<Entry<'a>> {
    layouts
        .iter()
        .map(|name| Entry::close(layout_row(name.clone(), name == current)))
        .collect()
}

/// A layout, the current one marked: a kit menu item.
fn layout_row<'a>(name: String, is_current: bool) -> Element<'a, Message> {
    crate::ui::kit::menu::entry(
        crate::ui::kit::menu::Item::new(name.clone(), Message::Layout(LayoutMsg::Switch(name)))
            .mark(crate::ui::kit::menu::Mark::Radio(is_current)),
    )
}

/// A status pill shown or hidden: a kit menu item with its check.
fn menu_row(
    label: std::borrow::Cow<'static, str>,
    checked: bool,
    msg: Message,
) -> Element<'static, Message> {
    crate::ui::kit::menu::entry(
        crate::ui::kit::menu::Item::new(label, msg)
            .mark(crate::ui::kit::menu::Mark::Check(checked)),
    )
}
