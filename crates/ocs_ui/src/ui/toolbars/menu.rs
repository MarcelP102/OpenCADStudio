//! The toolbars' right-click menu: the palettes, the
//! toolbars (a tick at each shown; with partial files loaded, a submenu
//! per customization group),
//! the toolbar size, the workspaces, the menu bar and status bar, Clean
//! Screen and Customize…; and the widget that opens it.

use iced::advanced::widget::{self, tree};
use iced::advanced::{layout, mouse, overlay, renderer, Layout, Shell, Widget};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::{Msg, ToolbarLayout};
use crate::ui::cui::{ButtonSize, CuiFile};
use crate::ui::kit::menu::{Item, Mark};
use crate::ui::message::Message;

/// The toolbar groups of the menu: the shipped and user toolbars first,
/// then one per loaded partial file; each with its listable toolbars
/// (alias, shown title), in file order.
pub fn groups(cui: &CuiFile, partials: &[String]) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = vec![(cui.group.clone(), Vec::new())];
    for group in partials {
        out.push((group.clone(), Vec::new()));
    }
    for toolbar in &cui.toolbars {
        let index = toolbar
            .alias
            .split_once(':')
            .and_then(|(group, _)| {
                partials
                    .iter()
                    .position(|p| p.eq_ignore_ascii_case(group))
                    .map(|k| k + 1)
            })
            .unwrap_or(0);
        out[index]
            .1
            .push((toolbar.alias.clone(), super::button::title(&toolbar.title)));
    }
    out.retain(|(_, toolbars)| !toolbars.is_empty());
    out
}

/// What the menu shows besides the toolbars, read from the app.
#[derive(Clone, Debug, Default)]
pub struct MenuState {
    /// The palettes: title, id and whether it is open.
    pub panels: Vec<(String, crate::ui::dock::PanelId, bool)>,
    /// The workspaces: name and shown title, and the current one's name.
    pub workspaces: Vec<crate::ui::cui::SwitchItem>,
    pub workspace: String,
    pub menu_bar: bool,
    pub status_bar: bool,
    pub size: ButtonSize,
    pub lockui: i16,
}

/// The submenus, in the order the menu lists them (`ToolbarMenu::sub`).
pub const SUB_PANELS: usize = 0;
pub const SUB_TOOLBARS: usize = 1;
pub const SUB_SIZE: usize = 2;
pub const SUB_WORKSPACES: usize = 3;

/// The menu's items, on `toolbar` (`None`: an empty band); `sub` is the
/// open submenu (one of the `SUB_` indices).
pub fn items(
    groups: Vec<(String, Vec<(String, String)>)>,
    layout: &ToolbarLayout,
    state: &MenuState,
    toolbar: Option<String>,
    sub: Option<usize>,
    group: Option<usize>,
) -> Vec<Item> {
    let msg = |m: Msg| Message::Toolbars(m);
    let submenu = |label: String, index: usize, rows: Vec<Item>| {
        Item::submenu(label, msg(Msg::MenuSub(Some(index))), rows).open(sub == Some(index))
    };
    let panels = state
        .panels
        .iter()
        .map(|(title, id, open)| {
            Item::new(title.clone(), msg(Msg::TogglePanel(*id))).mark(Mark::Check(*open))
        })
        .collect();
    // The toolbars; with more customization groups, a submenu of each.
    let toggles = |list: Vec<(String, String)>| -> Vec<Item> {
        list.into_iter()
            .map(|(alias, title)| {
                Item::new(title, msg(Msg::ToggleShown(alias.clone())))
                    .mark(Mark::Check(layout.is_shown(&alias)))
            })
            .collect()
    };
    let mut toolbars = Vec::new();
    if groups.len() > 1 {
        for (k, (name, list)) in groups.into_iter().enumerate() {
            toolbars.push(
                Item::submenu(name, msg(Msg::MenuGroup(Some(k))), toggles(list))
                    .open(group == Some(k)),
            );
        }
    } else {
        for (_, list) in groups {
            toolbars.extend(toggles(list));
        }
    }
    toolbars.push(Item::Separator);
    toolbars.push(Item::Heading(crate::tr!("toolbar", "menu-lock")));
    let on = |bit: i16| state.lockui > 0 && state.lockui & bit != 0;
    toolbars.push(
        Item::new(
            crate::tr!("toolbar", "lock-docked"),
            msg(Msg::ToggleLock(1)),
        )
        .mark(Mark::Check(on(1))),
    );
    toolbars.push(
        Item::new(
            crate::tr!("toolbar", "lock-floating"),
            msg(Msg::ToggleLock(4)),
        )
        .mark(Mark::Check(on(4))),
    );
    toolbars.push(Item::new(
        crate::tr!("toolbar", "menu-reset"),
        msg(Msg::Reset),
    ));
    let sizes = [
        (ButtonSize::Small, crate::tr!("toolbar", "size-small")),
        (ButtonSize::Large, crate::tr!("toolbar", "size-large")),
        (
            ButtonSize::ExtraLarge,
            crate::tr!("toolbar", "size-extra-large"),
        ),
    ]
    .into_iter()
    .map(|(choice, label)| {
        Item::new(label, msg(Msg::SetButtonSize(choice))).mark(Mark::Radio(choice == state.size))
    })
    .collect();
    let workspaces = state
        .workspaces
        .iter()
        .map(|item| {
            if item.is_separator() {
                return Item::Separator;
            }
            let row = Item::new(item.title.clone(), msg(Msg::Workspace(item.name.clone()))).mark(
                Mark::Radio(item.name.eq_ignore_ascii_case(&state.workspace)),
            );
            if item.description.is_empty() {
                row
            } else {
                row.tip(item.description.clone())
            }
        })
        .collect();
    let mut toolbars_row = submenu(
        crate::tr!("toolbar", "menu-toolbars"),
        SUB_TOOLBARS,
        toolbars,
    );
    if state.lockui > 0 {
        toolbars_row = toolbars_row.icon(crate::icon_assets::LOCK);
    }
    vec![
        submenu(crate::tr!("toolbar", "menu-panels"), SUB_PANELS, panels),
        toolbars_row,
        submenu(crate::tr!("toolbar", "menu-size"), SUB_SIZE, sizes),
        submenu(
            crate::tr!("toolbar", "menu-workspaces"),
            SUB_WORKSPACES,
            workspaces,
        ),
        Item::Separator,
        Item::new(
            crate::tr!("toolbar", "menu-menu-bar"),
            msg(Msg::ToggleMenuBar),
        )
        .mark(Mark::Check(state.menu_bar)),
        Item::new(
            crate::tr!("toolbar", "menu-status-bar"),
            msg(Msg::ToggleStatusBar),
        )
        .mark(Mark::Check(state.status_bar)),
        Item::Separator,
        Item::new(
            crate::tr!("toolbar", "menu-clean-screen"),
            msg(Msg::Run("CLEANSCREEN".into())),
        ),
        Item::new(
            crate::tr!("toolbar", "menu-customize"),
            msg(Msg::Customize(toolbar)),
        ),
    ]
}

/// The menu at `at` in a window `area` big, over a layer that closes it.
pub fn popup<'a>(items: Vec<Item>, at: Point, area: Size) -> Element<'a, Message> {
    use iced::widget::{container, mouse_area, stack, Space};
    let close = Message::Toolbars(Msg::MenuClose);
    let width = crate::ui::kit::menu::width(&items);
    let height = crate::ui::kit::menu::height(&items);
    let flyout = crate::ui::kit::menu::flyout_width(&items);
    // The submenus open to the right; near the right edge the whole menu
    // moves in.
    let x = at.x.min((area.width - width - flyout).max(0.0));
    let y = at.y.min((area.height - height).max(0.0));
    let catcher = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(close.clone())
        .on_right_press(close.clone());
    let room = area.height - y;
    // Coming onto another row closes the open submenu, not the menu.
    let leave_sub = Message::Toolbars(Msg::MenuSub(None));
    let leave_group = Message::Toolbars(Msg::MenuGroup(None));
    let menu = container(crate::ui::kit::menu::with_submenus_nested(
        items,
        vec![leave_sub, leave_group],
        room,
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(iced::Padding::ZERO.top(y).left(x));
    stack![catcher, menu].into()
}

/// Opens the toolbars' menu where `child` is right-clicked, on `toolbar`
/// (`None`: an empty band). The innermost one under the pointer answers.
pub struct RightPress<'a> {
    child: Element<'a, Message>,
    toolbar: Option<String>,
}

impl<'a> RightPress<'a> {
    pub fn new(toolbar: Option<String>, child: impl Into<Element<'a, Message>>) -> Self {
        Self {
            child: child.into(),
            toolbar,
        }
    }
}

impl<'a> Widget<Message, Theme, Renderer> for RightPress<'a> {
    fn diff(&mut self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.child));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn size(&self) -> Size<Length> {
        self.child.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event {
            if let Some(at) = cursor.position_over(layout.bounds()) {
                if !shell.is_event_captured() {
                    shell.publish(Message::Toolbars(Msg::MenuOpen(self.toolbar.clone(), at)));
                    shell.capture_event();
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.child.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.child
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.child.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<RightPress<'a>> for Element<'a, Message> {
    fn from(w: RightPress<'a>) -> Self {
        Element::new(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::style::kit_metrics as km;

    /// Coming onto a row of the menu closes an open submenu, never the
    /// menu itself (it did, once the pointer left the toolbars).
    #[test]
    fn hovering_a_row_keeps_the_menu_open() {
        let items = vec![
            Item::new("Lock", Message::Noop),
            Item::new("Customize", Message::Noop),
        ];
        let mut ui = iced_test::simulator::Simulator::with_size(
            iced::Settings::default(),
            (400.0, 300.0),
            popup(items, Point::new(20.0, 20.0), Size::new(400.0, 300.0)),
        );
        let row = Point::new(
            60.0,
            20.0 + km::MENU_PAD_Y + km::LINE + 1.5 * km::MENU_ITEM_H,
        );
        ui.point_at(row);
        ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: row,
        })]);
        let sent: Vec<Message> = ui.into_messages().collect();
        assert!(sent
            .iter()
            .any(|m| matches!(m, Message::Toolbars(Msg::MenuSub(None)))));
        assert!(!sent
            .iter()
            .any(|m| matches!(m, Message::Toolbars(Msg::MenuClose))));
    }

    /// With a partial file loaded, Toolbars lists the groups first, each a
    /// submenu of its toolbars; with none, the toolbars themselves.
    #[test]
    fn toolbars_are_grouped_by_file() {
        let groups = vec![
            ("OCS".to_string(), vec![("TB_DRAW".into(), "Draw".into())]),
            ("ET".to_string(), vec![("ET:TB_X".into(), "Extra".into())]),
        ];
        let layout = ToolbarLayout::default();
        let state = MenuState::default();
        let toolbars = |groups, group| {
            let items = items(groups, &layout, &state, None, Some(SUB_TOOLBARS), group);
            match items.into_iter().nth(SUB_TOOLBARS) {
                Some(Item::Submenu { items, .. }) => items,
                _ => panic!("the Toolbars submenu"),
            }
        };
        let rows = toolbars(groups.clone(), Some(1));
        let labels: Vec<(String, bool)> = rows
            .iter()
            .filter_map(|it| match it {
                Item::Submenu { label, open, .. } => Some((label.clone(), *open)),
                _ => None,
            })
            .collect();
        assert_eq!(labels, [("OCS".into(), false), ("ET".into(), true)]);
        match &rows[1] {
            Item::Submenu { items, .. } => {
                assert!(matches!(&items[0], Item::Action { label, .. } if label == "Extra"))
            }
            _ => panic!("ET's toolbars"),
        }
        let flat = toolbars(groups[..1].to_vec(), None);
        assert!(matches!(&flat[0], Item::Action { label, .. } if label == "Draw"));
        // Laid out with both submenus open, it does not panic.
        let all = items(groups, &layout, &state, None, Some(SUB_TOOLBARS), Some(1));
        let _ = iced_test::simulator::Simulator::with_size(
            iced::Settings::default(),
            (900.0, 400.0),
            popup(all, Point::new(20.0, 20.0), Size::new(900.0, 400.0)),
        );
    }
}
