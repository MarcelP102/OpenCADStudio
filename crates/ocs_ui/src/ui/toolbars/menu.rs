//! The toolbars' right-click menu: the toolbar list (one submenu per
//! customization group, a tick at each shown toolbar), the toolbar size,
//! the lock and Customize…, and the widget that opens it.

use iced::advanced::widget::{self, tree};
use iced::advanced::{layout, mouse, overlay, renderer, Layout, Shell, Widget};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::{Msg, ToolbarLayout};
use crate::ui::cui::{ButtonSize, CuiFile};
use crate::ui::kit::menu::{Item, Mark};
use crate::ui::message::Message;

/// Past this many toolbars a group's submenu ends in "More…".
pub const MAX_ROWS: usize = 30;

/// The toolbar groups of the menu: the shipped and user toolbars first,
/// then one per loaded partial file; each with its listable toolbars
/// (alias, shown title), in file order.
pub fn groups(cui: &CuiFile, partials: &[String]) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = vec![(cui.group.clone(), Vec::new())];
    for group in partials {
        out.push((group.clone(), Vec::new()));
    }
    for toolbar in cui.toolbars.iter().filter(|t| !t.flyout_only) {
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

/// The menu's items. `sub` is the open submenu (its index among the
/// submenus: the groups, then Toolbar size, then Lock toolbars).
pub fn items(
    groups: Vec<(String, Vec<(String, String)>)>,
    layout: &ToolbarLayout,
    size: ButtonSize,
    lockui: i16,
    toolbar: Option<String>,
    sub: Option<usize>,
) -> Vec<Item> {
    let msg = |m: Msg| Message::Toolbars(m);
    let mut items = vec![Item::Heading(crate::tr!("toolbar", "menu-toolbars"))];
    let mut index = 0usize;
    for (group, toolbars) in groups {
        let more = toolbars.len() > MAX_ROWS;
        let mut rows: Vec<Item> = toolbars
            .into_iter()
            .take(MAX_ROWS)
            .map(|(alias, title)| {
                Item::new(title, msg(Msg::ToggleShown(alias.clone())))
                    .mark(Mark::Check(layout.is_shown(&alias)))
            })
            .collect();
        if more {
            rows.push(Item::Separator);
            rows.push(Item::new(
                crate::tr!("toolbar", "menu-more"),
                msg(Msg::Customize(None)),
            ));
        }
        items.push(
            Item::submenu(group, msg(Msg::MenuSub(Some(index))), rows).open(sub == Some(index)),
        );
        index += 1;
    }
    items.push(Item::Separator);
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
        Item::new(label, msg(Msg::SetButtonSize(choice))).mark(Mark::Radio(choice == size))
    })
    .collect();
    items.push(
        Item::submenu(
            crate::tr!("toolbar", "menu-size"),
            msg(Msg::MenuSub(Some(index))),
            sizes,
        )
        .open(sub == Some(index)),
    );
    index += 1;
    let on = |bit: i16| lockui > 0 && lockui & bit != 0;
    let locks = vec![
        Item::new(
            crate::tr!("toolbar", "lock-docked"),
            msg(Msg::ToggleLock(1)),
        )
        .mark(Mark::Check(on(1))),
        Item::new(
            crate::tr!("toolbar", "lock-floating"),
            msg(Msg::ToggleLock(4)),
        )
        .mark(Mark::Check(on(4))),
    ];
    let mut lock = Item::submenu(
        crate::tr!("toolbar", "menu-lock"),
        msg(Msg::MenuSub(Some(index))),
        locks,
    )
    .open(sub == Some(index));
    if lockui > 0 {
        lock = lock.icon(crate::icon_assets::LOCK);
    }
    items.push(lock);
    items.push(Item::new(
        crate::tr!("toolbar", "menu-reset"),
        msg(Msg::Reset),
    ));
    items.push(Item::Separator);
    items.push(Item::new(
        crate::tr!("toolbar", "menu-customize"),
        msg(Msg::Customize(toolbar)),
    ));
    items
}

/// The menu at `at` in a window `area` big, over a layer that closes it.
pub fn popup<'a>(items: Vec<Item>, at: Point, area: Size) -> Element<'a, Message> {
    use iced::widget::{container, mouse_area, stack, Space};
    let close = Message::Toolbars(Msg::MenuClose);
    let width = crate::ui::kit::menu::width(&items);
    let height = crate::ui::kit::menu::height(&items);
    let flyout = items
        .iter()
        .filter_map(|it| match it {
            Item::Submenu { items, .. } => Some(crate::ui::kit::menu::width(items)),
            _ => None,
        })
        .fold(0.0_f32, f32::max);
    // The submenus open to the right; near the right edge the whole menu
    // moves in.
    let x = at.x.min((area.width - width - flyout).max(0.0));
    let y = at.y.min((area.height - height).max(0.0));
    let catcher = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(close.clone())
        .on_right_press(close.clone());
    let menu = container(crate::ui::kit::menu::with_submenus(items, close))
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
