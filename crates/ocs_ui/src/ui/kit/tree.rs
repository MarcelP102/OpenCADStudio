//! Rows of a tree or a plain list: indent, fold caret, icon, label and a
//! trailing control (a switch, a count), 18 px high like the grid's rows.
//! A row with [`TreeRow::guides`] is a roomier one, 28 px high, with lines
//! that show its parents and a ⋯ button for its menu ([`TreeRow::menu`]).

use crate::ui::message::Message;
use crate::ui::style::{chrome, kit_metrics as km, text};
use iced::widget::{button, container, mouse_area, row, text as label, Space};
use iced::{Background, Element, Length, Padding, Theme};

/// One row of a tree (or, at depth 0 without a caret, of a plain list).
/// Built with its setters, drawn with [`TreeRow::view`].
pub struct TreeRow<'a> {
    label: String,
    depth: u16,
    fold: Option<(bool, Message)>,
    caret_room: bool,
    icon: Option<Element<'a, Message>>,
    trailing: Option<Element<'a, Message>>,
    selected: bool,
    active: bool,
    muted: bool,
    shown: Option<bool>,
    tint: Option<Box<dyn Fn(&Theme) -> iced::Color + 'a>>,
    on_press: Option<Message>,
    on_double_click: Option<Message>,
    on_right_press: Option<Message>,
    guides: Option<super::Guides>,
    more: Option<RowMore<'a>>,
    /// Up and Down stop on the row (in a keyed tree).
    steps: bool,
}

/// A row's menu: what a right-click on the row sends, and the ⋯ button
/// that opens it too, for a row whose menu has something in it.
pub struct RowMenu<'a> {
    pub on_right_press: Message,
    pub more: Option<RowMore<'a>>,
}

/// The ⋯ button at the end of a row that has a menu.
pub struct RowMore<'a> {
    /// What the button does, given the row's label (its tooltip).
    pub tip: fn(&str) -> String,
    /// The row's menu is open.
    pub open: bool,
    /// Opens the menu, given how far the button's bottom right corner is
    /// from the pointer.
    pub on_press: Box<dyn Fn(iced::Vector) -> Message + 'a>,
}

/// A row named `label`.
pub fn tree_row<'a>(label: impl Into<String>) -> TreeRow<'a> {
    TreeRow {
        label: label.into(),
        depth: 0,
        fold: None,
        caret_room: false,
        icon: None,
        trailing: None,
        selected: false,
        active: true,
        muted: false,
        shown: None,
        tint: None,
        on_press: None,
        on_double_click: None,
        on_right_press: None,
        guides: None,
        more: None,
        steps: true,
    }
}

impl<'a> TreeRow<'a> {
    /// Indent the row `depth` levels (14 px each).
    pub fn depth(mut self, depth: u16) -> Self {
        self.depth = depth;
        self
    }

    /// A fold caret, `open` or closed, sending `toggle` when pressed.
    pub fn fold(mut self, open: bool, toggle: Message) -> Self {
        self.fold = Some((open, toggle));
        self
    }

    /// Keep the caret's room without a caret, so leaves line up with their
    /// foldable siblings.
    pub fn caret_room(mut self) -> Self {
        self.caret_room = true;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A control at the row's end (a switch, a count, a button).
    pub fn trailing(mut self, control: impl Into<Element<'a, Message>>) -> Self {
        self.trailing = Some(control.into());
        self
    }

    /// Paint the row as the selected one.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether the row's window is the active one: in one that is not, a
    /// selected row's accent is toned down.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Show the label muted (a row that states rather than does).
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// A dot before the label when `shown`, none when the element is set
    /// not to show: the label stays readable either way.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = Some(shown);
        self
    }

    /// The label in a colour of its own (a change's: added, modified,
    /// removed).
    pub fn tint(mut self, color: impl Fn(&Theme) -> iced::Color + 'a) -> Self {
        self.tint = Some(Box::new(color));
        self
    }

    /// Send `message` when the row is pressed.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Up and Down pass over the row: a press on it does more than pick
    /// (it starts a drag).
    pub fn no_step(mut self) -> Self {
        self.steps = false;
        self
    }

    /// Send `message` on a double-click; without one, a double-click on a
    /// row with a fold caret folds it.
    pub fn on_double_click(mut self, message: Message) -> Self {
        self.on_double_click = Some(message);
        self
    }

    /// Send `message` on a right-click.
    pub fn on_right_press(mut self, message: Message) -> Self {
        self.on_right_press = Some(message);
        self
    }

    /// Draw the tree's lines in the row, and the row 28 px high; `guides`
    /// is shared by the rows of one tree, which are viewed in the order
    /// they show.
    pub fn guides(mut self, guides: &super::Guides) -> Self {
        self.guides = Some(guides.clone());
        self
    }

    /// The row's menu, opened by a right-click and, in a row with
    /// [`TreeRow::guides`], by the ⋯ button at its end.
    pub fn menu(mut self, menu: RowMenu<'a>) -> Self {
        self.on_right_press = Some(menu.on_right_press);
        self.more = menu.more;
        self
    }

    /// The row.
    pub fn view(mut self) -> Element<'a, Message> {
        // The row's place among the tree's, and in a keyed tree a press
        // that says it came from there.
        let index = self.guides.as_ref().map(|guides| {
            guides.add(
                self.depth,
                self.selected,
                self.on_press.as_ref().filter(|_| self.steps),
            )
        });
        if let Some(guides) = self.guides.as_ref() {
            self.on_press = self.on_press.map(|press| guides.wrap(press));
        }
        let (row_h, indent, caret_w) = if self.guides.is_some() {
            (km::TREE_ROW_H, km::TREE_INDENT, km::TREE_CARET_W)
        } else {
            (km::ROW_H, km::INDENT, km::INDENT)
        };
        let tip = self.more.as_ref().map(|more| (more.tip)(&self.label));
        let double_click = self
            .on_double_click
            .or_else(|| self.fold.as_ref().map(|(_, toggle)| toggle.clone()));
        let mut cells = row![Space::new().width(f32::from(self.depth) * indent)]
            .spacing(0)
            .align_y(iced::Center)
            .height(Length::Fill);
        if let Some((open, toggle)) = self.fold {
            let caret = if open {
                crate::ui::icons::themed_arrow_down(km::CARET)
            } else {
                crate::ui::icons::themed_arrow_right(km::CARET)
            };
            cells = cells.push(
                button(container(caret).center(Length::Fill))
                    .on_press(toggle)
                    // Tab passes over the parts of a row.
                    .focusable(false)
                    .width(Length::Fixed(caret_w))
                    .height(Length::Fixed(row_h))
                    .padding(0)
                    .style(|_: &Theme, _| button::Style::default()),
            );
        } else if self.caret_room {
            cells = cells.push(Space::new().width(caret_w));
        }
        if let Some(icon) = self.icon {
            cells = cells.push(container(icon).padding(Padding::ZERO.right(km::TOOL_GAP)));
        }
        if let Some(shown) = self.shown {
            let dot = if shown { "•" } else { "" };
            cells = cells.push(
                container(label(dot).size(text::UI).line_height(text::line()))
                    .width(Length::Fixed(km::INDENT))
                    .center_x(Length::Fixed(km::INDENT)),
            );
        }
        let muted = self.muted;
        let tint = self.tint;
        cells = cells.push(
            super::one_line(label(self.label))
                .size(text::UI)
                .line_height(text::line())
                .width(Length::Fill)
                .style(move |theme: &Theme| iced::widget::text::Style {
                    color: Some(match &tint {
                        Some(tint) => tint(theme),
                        None if muted => chrome::muted(theme),
                        None => chrome::text(theme),
                    }),
                }),
        );
        if let Some(trailing) = self.trailing {
            cells = cells.push(trailing);
        }
        if self.more.is_some() {
            // The button's room, kept while it is hidden.
            cells = cells.push(Space::new().width(km::MORE_BUTTON + km::TOOL_GAP));
        }
        let selected = self.selected;
        let active = self.active;
        // A row that opens on a double click lights up like one that picks.
        let interactive = self.on_press.is_some() || double_click.is_some();
        let mut row_box = container(cells);
        if self.selected {
            // Found by `reveal_picked` to scroll it into view.
            row_box = row_box.id(iced::widget::Id::new(PICKED_ROW));
        }
        let row_box = row_box
            .width(Length::Fill)
            .height(Length::Fixed(row_h))
            .padding(Padding::ZERO.left(km::CELL_PAD_X).right(km::CELL_PAD_X));
        let drawn: Element<'a, Message> = if let Some(guides) = self.guides {
            let lit = self.more.as_ref().is_some_and(|more| more.open);
            let mut children = vec![row_box.into()];
            children.extend(tip.map(|tip| {
                let dots = include_bytes!("../../../../../assets/icons/ui/more.svg");
                super::tooltip(
                    container(crate::ui::icons::tinted(dots, km::MORE_ICON, chrome::muted))
                        .center(Length::Fixed(km::MORE_BUTTON)),
                    tip,
                    super::TipPosition::Top,
                )
            }));
            super::tree_frame::RowFrame {
                children,
                on_more: self.more.map(|more| more.on_press),
                index: index.unwrap_or_default(),
                guides,
                depth: self.depth,
                selected,
                active,
                lit,
                interactive,
            }
            .into()
        } else {
            flat_row(row_box, selected, active, interactive)
        };
        let mut area = mouse_area(drawn);
        if let Some(m) = self.on_press {
            area = area
                .on_press(m)
                .interaction(iced::mouse::Interaction::Pointer);
        }
        if let Some(m) = double_click {
            area = area.on_double_click(m);
        }
        if let Some(m) = self.on_right_press {
            area = area.on_right_press(m);
        }
        area.into()
    }
}

/// A row of a list without tree guides: its background lights up under the
/// pointer when it reacts to a press, and shows whether it is selected.
fn flat_row<'a>(
    row_box: container::Container<'a, Message>,
    selected: bool,
    active: bool,
    interactive: bool,
) -> Element<'a, Message> {
    let body = move |hovered: bool| {
        move |theme: &Theme| {
            let mut style = row_style(selected, hovered && interactive)(theme);
            if selected && !active {
                style.background = Some(Background::Color(chrome::row_selected_inactive(theme)));
            }
            style
        }
    };
    // Hover lights the whole row: the same row drawn lit under the
    // pointer would need the cells twice, so the hover is a layer of
    // its own under the content.
    let hover_layer = iced::widget::hover(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(km::ROW_H)),
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(km::ROW_H))
            .style(body(true)),
    );
    iced::widget::stack![hover_layer, row_box.style(body(false))].into()
}

/// The background of a list or tree row: `row_selected` when selected,
/// `hover` while hovered, nothing otherwise.
pub(super) fn row_style(selected: bool, hovered: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme: &Theme| container::Style {
        background: if selected {
            Some(Background::Color(chrome::row_selected(theme)))
        } else if hovered {
            Some(Background::Color(chrome::hover(theme)))
        } else {
            None
        },
        ..Default::default()
    }
}

/// The widget id of a picked tree row.
const PICKED_ROW: &str = "kit-tree-picked";

/// The id that marks a picked element other than a tree row (a tile of
/// a grid) for [`reveal_picked`].
pub fn picked_row_id() -> iced::widget::Id {
    iced::widget::Id::new(PICKED_ROW)
}

/// Scrolls the scrollable `scroll` just enough that its picked row (one
/// drawn `selected`) is in view; nothing when it already is or none is
/// picked. Run after the pick changed, once the tree is drawn anew.
pub fn reveal_picked(scroll: &'static str) -> iced::Task<Message> {
    iced::advanced::widget::operate(FindPicked {
        scroll: iced::widget::Id::new(scroll),
        view: None,
        row: None,
        inside: false,
    })
    .then(move |offset| match offset {
        Some(y) => iced::widget::operation::scroll_to(
            iced::widget::Id::new(scroll),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(y),
            },
        ),
        None => iced::Task::none(),
    })
}

/// Finds scrollable `scroll` and the picked row inside it, and works out
/// the offset that shows the row.
struct FindPicked {
    scroll: iced::widget::Id,
    /// The scrollable's height, its content's top and its offset.
    view: Option<(f32, f32, f32)>,
    /// The picked row's top and height.
    row: Option<(f32, f32)>,
    /// Between the scrollable and the next one: its rows are visited.
    inside: bool,
}

impl iced::advanced::widget::Operation<Option<f32>> for FindPicked {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<Option<f32>>),
    ) {
        operate(self);
    }

    fn container(&mut self, id: Option<&iced::widget::Id>, bounds: iced::Rectangle) {
        if self.inside && self.row.is_none() && id == Some(&iced::widget::Id::new(PICKED_ROW)) {
            self.row = Some((bounds.y, bounds.height));
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        bounds: iced::Rectangle,
        content_bounds: iced::Rectangle,
        translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        // Depth first: the rows of the scrollable come right after it,
        // before the next scrollable.
        self.inside = id == Some(&self.scroll);
        if self.inside {
            self.view = Some((bounds.height, content_bounds.y, translation.y));
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<Option<f32>> {
        let offset = match (self.view, self.row) {
            (Some((height, top, offset)), Some((row_y, row_h))) => {
                show_offset(height, offset, row_y - top, row_h)
            }
            _ => None,
        };
        iced::advanced::widget::operation::Outcome::Some(offset)
    }
}

/// The offset that shows a row at `row_top` (`row_h` high) in a view
/// `height` high now scrolled to `offset`: unchanged (`None`) when it is
/// in view, else with the row a third down the view.
fn show_offset(height: f32, offset: f32, row_top: f32, row_h: f32) -> Option<f32> {
    if row_top >= offset && row_top + row_h <= offset + height {
        return None;
    }
    Some((row_top - height / 3.0).max(0.0))
}
