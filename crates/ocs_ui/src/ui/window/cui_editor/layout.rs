//! The Customize window's frame, as the Options window's: the rail of
//! pages on the left (a page list on a narrow screen), the page on the
//! right (its title, the preview, the three columns) and the footer.

use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Element, Length};

use super::{msg, props, tools, tree, tree_menu, Ctx, Dialog, Msg, Node, Tab};
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::kit_metrics as km;
use crate::ui::style::panel_look as pl;
use crate::ui::style::ribbon_metrics as rm;
use crate::ui::style::settings as ss;
use crate::ui::style::toolbar_metrics as tm;

/// The Customization files menu.
const FILE_MENU_W: f32 = 260.0;
/// The tree's and the Command List's height in a narrow window, where the
/// columns stack.
const NARROW_LIST_H: f32 = 300.0;

/// The pages of the rail, by group.
fn groups() -> [(String, &'static [Tab]); 2] {
    [
        (
            crate::tr!("cui", "group-interface"),
            &[
                Tab::Workspaces,
                Tab::Ribbon,
                Tab::Toolbars,
                Tab::Qat,
                Tab::Menus,
                Tab::ShortcutMenus,
            ],
        ),
        (
            crate::tr!("cui", "group-input"),
            &[Tab::Keyboard, Tab::Aliases],
        ),
    ]
}

pub fn view_window<'a>(ctx: Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let tab = state.node.tab();
    let narrow = crate::ui::narrow();
    let side = if narrow {
        page_list(tab)
    } else {
        rail(&ctx, tab)
    };
    let content = match page(&ctx) {
        // The keys and the aliases: a card of rows in place of the columns.
        Some(page) => page,
        None => columns(&ctx, narrow),
    };
    let pane = column![
        column![pl::page_header(tab.label(), tab.hint()), content]
            .spacing(18)
            .padding(iced::Padding {
                top: 18.0,
                bottom: 8.0,
                left: if narrow { 16.0 } else { 28.0 },
                right: if narrow { 16.0 } else { 28.0 },
            })
            .height(Length::Fill),
        footer(&ctx, narrow),
    ]
    .width(Length::Fill)
    .height(Length::Fill);
    let body: Element<'a, Message> = if narrow {
        column![side, pane].into()
    } else {
        row![side, pane].into()
    };
    let body = container(body)
        .style(ss::window_style)
        .width(if ctx.sizing.width == Length::Fill {
            Length::Fill
        } else {
            Length::Fixed(super::WIDTH)
        })
        .height(if ctx.sizing.height == Length::Fill {
            Length::Fill
        } else {
            Length::Fixed(super::HEIGHT)
        });
    // Always the same shape (a drag catcher round the body, then the menu
    // and the dialog layers, empty when closed), so the trees keep their
    // scroll and a double-click its first click while these come and go.
    let mut catcher = iced::widget::mouse_area(body);
    if state.drag.is_some() {
        // Let go anywhere: the drag ends (over a tree row, after the drop).
        catcher = catcher
            .on_move(|at| msg(Msg::DragMove(at)))
            .on_release(msg(Msg::DragEnd))
            .interaction(iced::mouse::Interaction::Grabbing);
    }
    // The rows under a drag show the grabbing hand, not their own pointer.
    // Always wrapped: a new layer round the body would lose the trees'
    // scroll places.
    let catcher = kit::pointer_look(
        catcher,
        state
            .drag
            .is_some()
            .then_some(iced::mouse::Interaction::Grabbing),
    );
    let body = kit::press_at(catcher, |at, size| msg(Msg::PressAt(at, size)));
    let none = || -> Element<'a, Message> { Space::new().width(0).height(0).into() };
    // A row with nothing to offer (a palette of a workspace) opens no menu.
    let items = match (&state.tree_menu, state.menu_at) {
        (Some(target), Some(at)) => Some((tree_menu::items(&ctx, target), at)),
        _ => None,
    };
    let menu = match items {
        Some((items, mut at)) if !items.is_empty() => {
            // Under a row's ⋯ button: its right edge on the button's.
            if state.menu_below {
                at.x = (at.x - kit::menu::width(&items)).max(0.0);
            }
            kit::menu::popup_at(items, at, state.area, msg(Msg::MenuClose))
        }
        _ => none(),
    };
    let preview = super::drag_preview(state).unwrap_or_else(none);
    // Reset all keys or aliases? over the window.
    let ask = ctx
        .keys
        .as_ref()
        .and_then(super::super::shortcuts::reset_popup)
        .or_else(|| {
            ctx.aliases
                .as_ref()
                .and_then(super::super::alias_editor::reset_popup)
        })
        .unwrap_or_else(none);
    iced::widget::stack![body, preview, menu, ask].into()
}

/// The pages in groups, the picked one lit; at the foot the Customization
/// files menu and Manage changes.
fn rail<'a>(ctx: &Ctx<'a>, tab: Tab) -> Element<'a, Message> {
    let groups = groups()
        .into_iter()
        .map(|(caption, pages)| {
            let items = pages
                .iter()
                .map(|page| {
                    pl::nav_item(
                        page.icon(),
                        page.label(),
                        *page == tab,
                        msg(Msg::Tab(*page)),
                    )
                })
                .collect();
            (caption, items)
        })
        .collect();
    let manage = pl::nav_text_item(
        pl::art::EDIT,
        crate::tr!("cui", "manage-changes"),
        msg(Msg::Dialog(Some(Dialog::Manage))),
    );
    let manage = iced::widget::tooltip(
        manage,
        pl::tip_box(crate::tr!("cui", "manage-tip")),
        iced::widget::tooltip::Position::Right,
    )
    .gap(4);
    pl::rail_grouped(
        groups,
        vec![file_menu(ctx.state, ctx.main_replaced), manage.into()],
    )
}

/// A narrow window's page list in place of the rail, as Options has.
fn page_list<'a>(tab: Tab) -> Element<'a, Message> {
    let choices: Vec<(Tab, String)> = Tab::ALL.iter().map(|t| (*t, t.label())).collect();
    let pick = pl::choice_of(choices, &tab, |tab| msg(Msg::Tab(tab)));
    container(pick)
        .width(Length::Fill)
        .padding([12, 16])
        .style(ss::rail_style)
        .into()
}

/// Status on the left (what the last edit could not do, or a note); Cancel,
/// Apply and OK on the right, as in Options.
fn footer<'a>(ctx: &Ctx<'a>, narrow: bool) -> Element<'a, Message> {
    let state = ctx.state;
    let status: Element<'a, Message> = match (&state.error, &state.note) {
        (Some(error), _) => text(error.clone()).size(12).color(pl::DANGER()).into(),
        (None, Some(note)) => text(note.clone()).size(12).color(pl::MUTED()).into(),
        (None, None) if ctx.changed => text(crate::tr!("options", "unapplied"))
            .size(12)
            .color(pl::ACCENT())
            .into(),
        (None, None) => Space::new().into(),
    };
    let cancel = pl::secondary_button(crate::tr!("cui", "cancel"), Some(msg(Msg::Cancel)));
    let apply = pl::secondary_button(
        crate::tr!("cui", "apply"),
        ctx.changed.then(|| msg(Msg::Apply)),
    );
    let ok = pl::primary_button(crate::tr!("cui", "ok"), Some(msg(Msg::Ok)));
    let footer: Element<'a, Message> = if narrow {
        column![
            status,
            row![Space::new().width(Length::Fill), cancel, apply, ok].spacing(10),
        ]
        .spacing(8)
        .into()
    } else {
        row![
            container(status).width(Length::Fill).clip(true),
            cancel,
            apply,
            ok
        ]
        .spacing(10)
        .align_y(iced::Center)
        .into()
    };
    container(footer)
        .padding(if narrow { [10, 16] } else { [12, 28] })
        .into()
}

/// The Keyboard Shortcuts or Command Aliases page, on those tabs: it fills
/// the place of the columns.
fn page<'a>(ctx: &Ctx<'a>) -> Option<Element<'a, Message>> {
    let page: Element<'a, Message> = match ctx.state.node {
        Node::Keyboard => {
            let keys = ctx.keys.as_ref()?;
            let none = |_: &str| String::new();
            let does: &dyn Fn(&str) -> String = ctx.does.as_deref().unwrap_or(&none);
            super::super::shortcuts::page(keys, does, |n| msg(Msg::SelectKey(n)))
        }
        Node::Aliases => super::super::alias_editor::page(ctx.aliases.as_ref()?),
        _ => return None,
    };
    Some(container(page).height(Length::Fill).into())
}

/// The preview on top, on the pages with one, then the tree, the
/// properties and the Command List side by side (stacked when narrow).
fn columns<'a>(ctx: &Ctx<'a>, narrow: bool) -> Element<'a, Message> {
    let list_h = if narrow {
        Length::Fixed(NARROW_LIST_H)
    } else {
        Length::Fill
    };
    let tree = column![
        tree_head(ctx),
        well(
            scrollable(tree::view(ctx))
                .id(iced::widget::Id::new(tree::TREE_ID))
                .direction(scrollable::Direction::Vertical(pl::thin_bar()))
                .style(pl::scroll_style)
                .height(Length::Fill),
        ),
    ]
    .spacing(8)
    .height(list_h);
    // The Command List's search stays put at the top of its box; its rows
    // scroll, and only those in view are built (see `tools::list`).
    let rows = scrollable(tools::list(ctx))
        .id(iced::widget::Id::new(tools::LIST_ID))
        .on_scroll(|viewport| {
            msg(Msg::ListScroll(
                viewport.absolute_offset().y,
                viewport.bounds().height,
            ))
        })
        .direction(scrollable::Direction::Vertical(pl::thin_bar()))
        .style(pl::scroll_style)
        .height(Length::Fill);
    let list = column![tools::head(ctx), well(column![tools::search(ctx), rows]),]
        .spacing(8)
        .height(list_h);
    let preview = preview(ctx);
    if narrow {
        let stacked = column![tree, props::view(ctx), list].spacing(km::CUI_COLUMN_GAP);
        let stacked = match preview {
            Some(preview) => column![preview, stacked].spacing(km::CUI_COLUMN_GAP),
            None => column![stacked],
        };
        return scrollable(container(stacked).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .direction(scrollable::Direction::Vertical(pl::thin_bar()))
        .style(pl::scroll_style)
        .height(Length::Fill)
        .into();
    }
    // The scroll bar runs in the gap to the Command List, so both gaps are
    // as wide.
    let props = scrollable(container(props::view(ctx)).padding(iced::Padding {
        right: km::CUI_COLUMN_GAP,
        bottom: 12.0,
        ..Default::default()
    }))
    .direction(scrollable::Direction::Vertical(pl::thin_bar()))
    .style(pl::scroll_style)
    .width(Length::Fill)
    .height(Length::Fill);
    let three = row![
        container(tree).width(Length::Fixed(km::CUI_TREE_W)),
        Space::new().width(km::CUI_COLUMN_GAP),
        props,
        container(list).width(Length::Fixed(km::CUI_LIST_W)),
    ]
    .height(Length::Fill);
    match preview {
        Some(preview) => column![preview, three]
            .spacing(km::CUI_COLUMN_GAP)
            .height(Length::Fill)
            .into(),
        None => three.into(),
    }
}

/// The tree's heading: the page's name, then + (what the page adds), and
/// separator, up, down and delete for the picked row, each enabled as the
/// row's right-click menu has it.
fn tree_head<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let actions = tree_menu::actions(ctx);
    let (add_tip, add) = match actions.add {
        Some((tip, m)) => (tip, Some(m)),
        None => (String::new(), None),
    };
    let rule = container(Space::new().width(1).height(16))
        .style(|_: &iced::Theme| pl::fill(pl::DIVIDER()));
    row![
        text(ctx.state.node.tab().label())
            .size(13)
            .color(pl::MUTED()),
        Space::new().width(Length::Fill),
        pl::icon_button(pl::art::PLUS, add_tip, add),
        container(rule).padding([0, 2]),
        pl::icon_button(
            pl::art::MINUS,
            crate::tr!("cui", "append-separator"),
            actions.separator,
        ),
        pl::icon_button(pl::art::UP, crate::tr!("cui", "move-up"), actions.up),
        pl::icon_button(pl::art::DOWN, crate::tr!("cui", "move-down"), actions.down),
        pl::icon_button_tinted(
            pl::art::TRASH,
            crate::tr!("cui", "delete"),
            actions.delete,
            pl::DANGER(),
        ),
    ]
    .spacing(2)
    .padding(iced::Padding::ZERO.left(4))
    .align_y(iced::Center)
    .height(Length::Fixed(pl::HEAD_H))
    .into()
}

/// The preview box of the page: the picked toolbar, the picked ribbon tab
/// or panel, or the Quick Access Toolbar, as the app draws them, in a box
/// as high as one of them that scrolls inside (picking a row never moves the
/// page). The pages without one get none.
fn preview<'a>(ctx: &Ctx<'a>) -> Option<Element<'a, Message>> {
    let faint =
        |words: String| -> Element<'a, Message> { text(words).size(13).color(pl::FAINT()).into() };
    let size = ctx
        .toolbar_look
        .as_ref()
        .map(|look| look.size)
        .unwrap_or_default();
    let (content, height) = match ctx.state.node {
        Node::Toolbars => (
            ctx.state
                .toolbar
                .as_deref()
                .and_then(|alias| ctx.cui.toolbar(alias))
                .and_then(|toolbar| props::toolbar_preview(ctx, toolbar))
                .unwrap_or_else(|| faint(crate::tr!("cui", "preview-pick-toolbar"))),
            tm::button(size) + 2.0 * tm::FLOAT_BORDER,
        ),
        Node::RibbonTabs | Node::RibbonPanels => (
            super::ribbon::preview(ctx)
                .unwrap_or_else(|| faint(crate::tr!("cui", "preview-pick-ribbon"))),
            // A panel with its title, and the lines round it.
            rm::TOOL_AREA_H + 2.0 * crate::ui::icons::hairline(),
        ),
        Node::Qat => {
            let ribbon = ctx.ribbon?;
            let items = ctx
                .cui
                .qat
                .as_ref()
                .map(|qat| crate::ui::cui::qat::to_ribbon_placed(qat, ctx.cui))
                .unwrap_or_default();
            (
                ribbon.qat_preview(&items, |index| msg(Msg::SelectQat(index))),
                rm::QAT_BUTTON + 8.0,
            )
        }
        _ => return None,
    };
    Some(pl::preview_well(content, height))
}

/// A framed, inset area filling its column: a tree, a list.
fn well<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(4)
        .style(pl::well_style)
        .into()
}

/// The Customization files menu at the rail's foot: load the main file or
/// save it as a copy, take the shipped one back, load or start a partial
/// file, import workspaces, show the file in its folder.
fn file_menu<'a>(state: &super::State, main_replaced: bool) -> Element<'a, Message> {
    use crate::ui::dropdown_list::DropdownList;
    const ID: &str = "file";
    let open = state.list == Some(ID);
    let option =
        |label: String, key: &'static str, m: Msg| kit::dropdown_option(label, key, msg(m), false);
    let mut rows = vec![
        option(crate::tr!("cui", "load-main"), "main", Msg::LoadMain),
        option(crate::tr!("cui", "save-main-as"), "save", Msg::SaveMainAs),
    ];
    if main_replaced {
        rows.push(option(
            crate::tr!("cui", "restore-main"),
            "shipped",
            Msg::RestoreMain,
        ));
    }
    rows.extend([
        option(crate::tr!("cui", "load-partial"), "load", Msg::LoadPartial),
        option(crate::tr!("cui", "new-partial"), "new", Msg::NewPartial),
        option(
            crate::tr!("cui", "import-workspaces"),
            "workspaces",
            Msg::ImportWorkspaces,
        ),
        option(crate::tr!("cui", "show-file"), "folder", Msg::ShowFile),
    ]);
    let head = pl::nav_text_item(
        pl::art::FILE,
        crate::tr!("cui", "files"),
        msg(Msg::List((!open).then_some(ID))),
    );
    kit::dropdown(
        head,
        DropdownList::new(rows).on_escape(msg(Msg::List(None))),
        FILE_MENU_W,
        msg(Msg::List(None)),
        open,
    )
}
