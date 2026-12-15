//! Classic pull-down menus above the ribbon (MENUBAR 1). Every entry runs a
//! command, so the menus stay a view of the command set rather than a second
//! implementation of it.

use crate::ui::cui;
use crate::ui::message::Message;
use crate::ui::style::{chrome, kit_metrics as km, text as ui_text};
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Widget};
use iced::advanced::{mouse, overlay, renderer, Shell};
use iced::widget::{button, container, mouse_area, row, text, Space};
use iced::{
    Background, Border, Element, Event, Fill, Length, Rectangle, Renderer, Shadow, Size, Theme,
    Vector,
};
use iced_aw::menu::{DrawPath, Item, Menu, MenuBar};

/// Height of the menu row, and of a menu title in it.
const ROW_H: f32 = 25.0;
const TITLE_H: f32 = 20.0;

use crate::ui::messages::TabMsg;

/// Where the classic pull-down menus show (MENUBAR 1). Kept with the menu
/// bar, so the views that offer the choice need nothing from the app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MenuBarPosition {
    /// In the app's title bar, as long as the window holds them there;
    /// otherwise in a row of their own.
    TitleBar,
    /// In a row of their own under the title bar.
    #[default]
    OwnRow,
}

/// The menus in effect and the toolbars the generated Toolbars submenu
/// lists. The app keeps it (in the ribbon) and makes a new one when the
/// customization changes.
#[derive(Clone, Debug)]
pub struct MenuSet {
    menus: Vec<cui::Menu>,
    /// Alias and title of each listable toolbar.
    toolbars: Vec<(String, String)>,
    /// Counts the changes, so cached rows are rebuilt.
    generation: u64,
}

impl Default for MenuSet {
    /// The shipped customization's menus.
    fn default() -> Self {
        Self::new(cui::main_cui(), 0)
    }
}

impl MenuSet {
    /// The menus of `file` (the customization in effect); `generation`
    /// counts the sets made, so each new one is told apart.
    pub fn new(file: &cui::CuiFile, generation: u64) -> Self {
        Self {
            menus: file.menus.clone(),
            toolbars: listable_toolbars(file),
            generation,
        }
    }

    /// The menus of `file`, replacing this set.
    pub fn next(&self, file: &cui::CuiFile) -> Self {
        Self::new(file, self.generation + 1)
    }

    /// The menus workspace `name` of `file` shows, in its order (every
    /// menu when it lists none), replacing this set.
    pub fn next_for(&self, file: &cui::CuiFile, name: &str) -> Self {
        let mut set = self.next(file);
        if let Some(ids) = file.workspace(name).and_then(cui::Workspace::shown_menus) {
            set.menus = ids
                .into_iter()
                .filter_map(|id| file.menu(id).cloned())
                .collect();
        }
        set
    }

    /// The pull-down menus, in menu-bar order.
    pub fn menus(&self) -> &[cui::Menu] {
        &self.menus
    }
}

fn listable_toolbars(file: &cui::CuiFile) -> Vec<(String, String)> {
    file.toolbars
        .iter()
        .map(|toolbar| (toolbar.alias.clone(), toolbar.title.clone()))
        .collect()
}

/// A menu's or item's title as shown: a shipped one translated, without the
/// `&` that marks its mnemonic.
pub fn shown_title(title: &str) -> String {
    let plain = cui::xml::without_diesel(title)
        .replace("&&", "\u{1}")
        .replace('&', "")
        .replace('\u{1}', "&");
    crate::t!(&plain).into_owned()
}

/// The labels of `menus` with DIESEL in them (`$(if,$(getvar,GRIDMODE),!.)&Grid`),
/// each once: the app evaluates them for [`MenuContext::diesel`].
pub fn diesel_labels(menus: &[cui::Menu]) -> Vec<String> {
    fn walk(items: &[cui::MenuItem], out: &mut Vec<String>) {
        for item in items {
            let title = match item {
                cui::MenuItem::Item(tool) => &tool.title,
                cui::MenuItem::Sub(sub) => {
                    walk(&sub.items, out);
                    &sub.title
                }
                _ => continue,
            };
            if title.contains("$(") && !out.contains(title) {
                out.push(title.clone());
            }
        }
    }
    let mut out = Vec::new();
    for menu in menus {
        walk(&menu.items, &mut out);
    }
    out
}

/// A label as shown and its marks: its DIESEL's value when `diesel` has
/// one (a value that could not be worked out leaves the DIESEL out), then
/// `!.` before the text ticks the item and `~` greys it out.
fn marked_title(title: &str, diesel: &[(String, String)]) -> (String, bool, bool) {
    let value = diesel
        .iter()
        .find(|(raw, _)| raw == title)
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.contains("$?"));
    let mut rest = match value {
        Some(value) => value.to_string(),
        None => cui::xml::without_diesel(title).into_owned(),
    };
    let (mut ticked, mut greyed) = (false, false);
    loop {
        if let Some(after) = rest.strip_prefix("!.") {
            ticked = true;
            rest = after.to_string();
        } else if let Some(after) = rest.strip_prefix('~') {
            greyed = true;
            rest = after.to_string();
        } else {
            break;
        }
    }
    (shown_title(&rest), ticked, greyed)
}

/// Whether the Start tab keeps menu `menu`: it has no drawing for the
/// others.
fn start_menu(menu: &cui::Menu) -> bool {
    START_MENUS.contains(&menu.alias.to_ascii_lowercase().as_str())
}

const ENTRY_H: f32 = km::MENU_ITEM_H;
const ICON: f32 = crate::ui::style::ribbon_metrics::SMALL_ICON;
/// A row's label and the shortcut and aliases at its end.
const LABEL_SIZE: f32 = ui_text::UI;
const TAIL_SIZE: f32 = ui_text::UI;
/// Gap between a row's parts, its side padding, the least gap before the
/// shortcut, and the submenu arrow.
const ROW_SPACING: f32 = 8.0;
const ROW_PAD: f32 = km::MENU_PAD_X;
const TAIL_GAP: f32 = 8.0;
const ARROW: f32 = km::CARET;
/// The menus the Start tab keeps: it has no drawing for the others.
const START_MENUS: [&str; 3] = ["mnfile", "mnwindow", "mnhelp"];

/// What the menu bar shows besides its fixed menus.
pub struct MenuContext<'a> {
    /// The open drawings the Window menu lists: tab index and name.
    pub drawings: Vec<(usize, String)>,
    /// The command aliases (alias → command), shown after the shortcuts.
    pub aliases: &'a rustc_hash::FxHashMap<String, String>,
    /// The Start tab is on show: only File, Window and Help.
    pub is_start: bool,
    /// The toolbars on show (aliases): ticked in the Toolbars submenu.
    pub shown_toolbars: Vec<String>,
    /// The menus in effect.
    pub set: &'a MenuSet,
    /// The DIESEL labels (see [`diesel_labels`]) and their values now.
    pub diesel: Vec<(String, String)>,
    /// The height the menus can hang down in: a longer list ends in More.
    pub room: f32,
}

/// The menu bar, one pull-down per menu, as a row across the window.
pub fn view<'a>(context: MenuContext<'_>) -> Element<'a, Message> {
    menus(context, Fill)
}

/// The menu bar as wide as its menus, for the app's title bar, where the
/// rest of the row moves the window.
pub fn view_inline<'a>(context: MenuContext<'_>) -> Element<'a, Message> {
    menus(context, iced::Length::Shrink)
}

fn menus<'a>(context: MenuContext<'_>, width: iced::Length) -> Element<'a, Message> {
    let set = context.set;
    let menus = menu_rows(
        set,
        context.aliases,
        &context.shown_toolbars,
        &context.diesel,
    );
    let roots = set
        .menus
        .iter()
        .zip(menus.iter())
        .filter(|(def, _)| !context.is_start || start_menu(def))
        .map(|(def, rows)| {
            let mut extra = Vec::new();
            if def.alias.eq_ignore_ascii_case("mnWindow") && !context.drawings.is_empty() {
                extra.push(Row::Sep);
                extra.extend(context.drawings.iter().enumerate().map(|(n, (tab, name))| {
                    Row::Cmd {
                        icon: None,
                        label: format!("{} {name}", n + 1),
                        tail: String::new(),
                        on_press: Some(Box::new(Message::Tab(TabMsg::Switch(*tab)))),
                    }
                }));
            }
            let rows: Vec<&Row> = rows.iter().chain(&extra).collect();
            // The menu hangs from under its title.
            let top = TITLE_H + 1.0;
            Item::with_menu(
                Title::new(
                    container(text(shown_title(&def.title)).size(12))
                        .center_y(TITLE_H)
                        .padding([0, 9]),
                ),
                menu(
                    &rows,
                    0.0,
                    rows_within(context.room - top),
                    top,
                    context.room,
                ),
            )
        })
        .collect::<Vec<_>>();
    // A workspace whose menus are all gone shows no menus; the bar's
    // widget cannot be built without one.
    if roots.is_empty() {
        return Space::new().width(width).height(TITLE_H).into();
    }
    let bar = MenuBar::new(roots)
        .close_on_item_click_global(true)
        // The open menu's title stays lit while the pointer is in the menu.
        .draw_path(DrawPath::Backdrop)
        .style(|theme: &Theme, _| iced_aw::style::menu_bar::Style {
            bar_background: Background::Color(chrome::bar(theme)),
            bar_border: Border::default(),
            bar_shadow: Default::default(),
            menu_background: Background::Color(chrome::panel(theme)),
            menu_border: Border {
                color: chrome::border(theme),
                // One physical pixel, as the padding and the submenu
                // overlap it lines up with.
                width: crate::ui::icons::hairline(),
                radius: 0.0.into(),
            },
            menu_shadow: Default::default(),
            path: Background::Color(chrome::hover(theme)),
            path_border: Border::default(),
        });
    // The open menu takes every event, so the redraw is passed on past it:
    // the widgets under it would draw greyed out without it.
    let bar = crate::ui::redraw_through::redraw_through(bar);
    // Where the menus are, for the keyboard menu (Alt+letter) to open under
    // its title, in the title bar or the row of its own.
    container(crate::ui::wrap_bar::PosReport::new(MENUS_ID, bar))
        .padding(iced::Padding {
            top: 1.0,
            ..iced::Padding::ZERO
        })
        .height(ROW_H)
        .width(width)
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(chrome::bar(theme))),
            ..Default::default()
        })
        .into()
}

/// The menu titles' place on screen, as last drawn.
pub const MENUS_ID: &str = "menu_bar_menus";

/// The width the menu titles take side by side (as the bar draws them).
pub fn menus_width(set: &MenuSet, is_start: bool) -> f32 {
    set.menus
        .iter()
        .filter(|menu| !is_start || start_menu(menu))
        .map(|menu| title_width(&shown_title(&menu.title)))
        .sum()
}

/// One menu title's width: its text and the padding on both sides.
fn title_width(label: &str) -> f32 {
    crate::ui::style::text_metrics::width(label, 12.0, false) + 18.0
}

/// The menu whose (translated) title starts with `letter`, for Alt+letter,
/// and where its title sits along the bar.
pub fn menu_for_letter(set: &MenuSet, letter: char, is_start: bool) -> Option<(usize, f32)> {
    let letter = letter.to_uppercase().next()?;
    let mut x = 0.0;
    for (index, menu) in set.menus.iter().enumerate() {
        if is_start && !start_menu(menu) {
            continue;
        }
        let label = shown_title(&menu.title);
        // The letter after `&`, else the first.
        let marked = menu
            .title
            .split_once('&')
            .and_then(|(_, rest)| rest.chars().next())
            .filter(|c| *c != '&');
        let key = marked
            .and_then(|c| c.to_uppercase().next())
            .or_else(|| label.chars().next().and_then(|c| c.to_uppercase().next()));
        if key == Some(letter) {
            return Some((index, x));
        }
        x += title_width(&label);
    }
    None
}

/// Menu `index` as a keyboard-driven shortcut menu: its commands, its
/// submenus (deeper levels flattened into them), every row with a letter.
pub fn keyboard_menu(
    set: &MenuSet,
    index: usize,
    aliases: &rustc_hash::FxHashMap<String, String>,
    shown_toolbars: &[String],
    diesel: &[(String, String)],
    open: Option<crate::ui::popup::context_menu::SubmenuId>,
) -> Option<crate::ui::popup::context_menu::ContextMenu> {
    use crate::ui::popup::context_menu::{menu_line_item, ContextMenu, MenuRow, SubmenuId};
    let menus = menu_rows(set, aliases, shown_toolbars, diesel);
    let rows = menus.get(index)?;
    fn item(row: &Row) -> Option<crate::ui::popup::context_menu::MenuItem> {
        let Row::Cmd {
            icon,
            label,
            tail,
            on_press,
        } = row
        else {
            return None;
        };
        let line = match on_press.as_deref() {
            Some(Message::MenuCommand(line)) => Some(line.clone()),
            _ => None,
        };
        Some(menu_line_item(label.clone(), line, tail.clone(), *icon))
    }
    fn flatten(rows: &[Row], out: &mut Vec<crate::ui::popup::context_menu::MenuItem>) {
        for row in rows {
            match row {
                Row::Sub(_, inner) => flatten(inner, out),
                _ => out.extend(item(row)),
            }
        }
    }
    let mut out = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        match row {
            Row::Sep => out.push(MenuRow::Separator),
            Row::Sub(label, inner) => {
                let id = SubmenuId::MenuBar(n as u16);
                let mut items = Vec::new();
                flatten(inner, &mut items);
                out.push(MenuRow::Submenu {
                    id,
                    label: label.clone(),
                    icon: None,
                    items,
                    open: open == Some(id),
                });
            }
            _ => out.extend(item(row).map(MenuRow::Item)),
        }
    }
    crate::ui::popup::context_menu::give_mnemonics(&mut out);
    Some(ContextMenu::from_rows(out))
}

/// The rows of every menu, in `MENUS` order: built again only when the
/// language, the alias → command table or the toolbars on show change,
/// since the bar is built every frame.
fn menu_rows(
    set: &MenuSet,
    aliases: &rustc_hash::FxHashMap<String, String>,
    shown_toolbars: &[String],
    diesel: &[(String, String)],
) -> std::rc::Rc<Vec<Vec<Row>>> {
    use std::hash::{Hash, Hasher};
    type Menus = std::rc::Rc<Vec<Vec<Row>>>;
    thread_local! {
        static CACHE: std::cell::RefCell<Option<((u64, u64), Menus)>> =
            const { std::cell::RefCell::new(None) };
    }
    // A fingerprint of the table, the same whatever order it is read in.
    let fingerprint = aliases.iter().fold(aliases.len() as u64, |acc, pair| {
        let mut hasher = rustc_hash::FxHasher::default();
        pair.hash(&mut hasher);
        acc ^ hasher.finish()
    });
    let shown_print = {
        let mut hasher = rustc_hash::FxHasher::default();
        shown_toolbars.hash(&mut hasher);
        diesel.hash(&mut hasher);
        hasher.finish()
    };
    let key = (
        crate::i18n::language_generation(),
        fingerprint ^ set.generation.rotate_left(32) ^ shown_print.rotate_left(16),
    );
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((seen, menus)) = cache.as_ref() {
            if *seen == key {
                return menus.clone();
            }
        }
        let by_command = group_aliases(aliases);
        let menus: Menus = std::rc::Rc::new(
            set.menus
                .iter()
                .map(|menu| {
                    rows(
                        &menu.items,
                        &set.toolbars,
                        shown_toolbars,
                        &by_command,
                        diesel,
                    )
                })
                .collect(),
        );
        *cache = Some((key, menus.clone()));
        menus
    })
}

/// The aliases of each command, sorted, from the alias → command table.
fn group_aliases(
    aliases: &rustc_hash::FxHashMap<String, String>,
) -> rustc_hash::FxHashMap<String, Vec<String>> {
    let mut by_command: rustc_hash::FxHashMap<String, Vec<String>> = Default::default();
    for (alias, command) in aliases {
        by_command
            .entry(command.to_uppercase())
            .or_default()
            .push(alias.to_uppercase());
    }
    for list in by_command.values_mut() {
        list.sort_unstable_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    }
    by_command
}

/// Whether OCS has the command a menu line (or macro) starts, or the user
/// made it.
pub fn implemented(line: &str) -> bool {
    built_in(line)
        || cui::xml::macro_command(line).is_some_and(|verb| crate::ui::user_commands::exists(&verb))
}

/// Whether the command a line starts is one of OCS's own.
pub fn built_in(line: &str) -> bool {
    thread_local! {
        static KNOWN: rustc_hash::FxHashSet<&'static str> =
            crate::command::all_registered_command_names().into_iter().collect();
    }
    let Some(verb) = cui::xml::macro_command(line) else {
        return false;
    };
    let verb = verb.trim_start_matches('\'');
    KNOWN.with(|known| known.contains(verb))
}

/// A menu item as the command search lists it.
pub struct SearchEntry {
    pub label: String,
    /// The menu and submenus it is in, e.g. `File › Drawing Utilities`.
    pub path: String,
    /// Its command line.
    pub line: String,
    pub icon: Option<&'static [u8]>,
}

/// The label and icon of the first menu item that runs the command line
/// `line` (ignoring case), whether OCS has the command or not.
pub fn entry_for_line(menus: &[cui::Menu], line: &str) -> Option<(String, Option<&'static [u8]>)> {
    fn walk(items: &[cui::MenuItem], line: &str) -> Option<(String, Option<&'static [u8]>)> {
        items.iter().find_map(|item| match item {
            cui::MenuItem::Item(tool)
                if cui::xml::macro_as_line(&tool.command)
                    .is_some_and(|own| own.eq_ignore_ascii_case(line)) =>
            {
                Some((shown_title(&tool.title), item_icon(tool)))
            }
            cui::MenuItem::Sub(sub) => walk(&sub.items, line),
            _ => None,
        })
    }
    menus.iter().find_map(|menu| walk(&menu.items, line.trim()))
}

/// Every menu item that runs a command, in menu order.
pub fn search_entries(menus: &[cui::Menu]) -> Vec<SearchEntry> {
    fn walk(items: &[cui::MenuItem], path: &str, out: &mut Vec<SearchEntry>) {
        for item in items {
            match item {
                // The menu greys out what has no command yet; search leaves
                // it out rather than offer it as runnable.
                cui::MenuItem::Item(tool) if implemented(&tool.command) => out.push(SearchEntry {
                    label: shown_title(&tool.title),
                    path: path.to_string(),
                    line: tool.command.clone(),
                    icon: item_icon(tool),
                }),
                cui::MenuItem::Item(_) | cui::MenuItem::Separator | cui::MenuItem::Kept(_) => {}
                cui::MenuItem::Sub(sub) => {
                    walk(
                        &sub.items,
                        &format!("{path} › {}", shown_title(&sub.title)),
                        out,
                    );
                }
            }
        }
    }
    let mut out = Vec::new();
    for menu in menus {
        walk(&menu.items, &shown_title(&menu.title), &mut out);
    }
    out
}

/// One row of a menu before it is drawn, so the menu can be as wide as its
/// widest row.
enum Row {
    /// A command: its icon, label, shortcut and aliases, and what a click
    /// sends (`None` while OCS does not have the command yet).
    Cmd {
        icon: Option<&'static [u8]>,
        label: String,
        tail: String,
        on_press: Option<Box<Message>>,
    },
    Sep,
    Sub(String, Vec<Row>),
}

impl Row {
    /// The width the row needs.
    fn width(&self) -> f32 {
        use crate::ui::style::text_metrics::width;
        let (label, end) = match self {
            Row::Cmd { label, tail, .. } if tail.is_empty() => (label, 0.0),
            Row::Cmd { label, tail, .. } => (label, TAIL_GAP + width(tail, TAIL_SIZE, false)),
            Row::Sub(label, _) => (label, TAIL_GAP + ARROW),
            Row::Sep => return 0.0,
        };
        // Icon, label, filler and tail with a gap between each.
        ROW_PAD + ICON + 3.0 * ROW_SPACING + width(label, LABEL_SIZE, false) + end + ROW_PAD
    }
}

/// The rows a menu shows at most in `room` px of height (at least 3).
fn rows_within(room: f32) -> usize {
    ((room - 2.0) / ENTRY_H).floor().max(3.0) as usize
}

/// Where a submenu of `len` rows from the row at `y` goes in a window
/// `h` high: the most rows it shows and its top. It hangs down from the
/// row; one that does not fit is moved up to end at the row, so it takes
/// the side with more room.
fn place(y: f32, len: usize, h: f32) -> (usize, f32) {
    let (below, above) = (h - y, y + ENTRY_H);
    let tall = |n: usize| n as f32 * ENTRY_H + 2.0;
    if tall(len) <= below || below >= above {
        (rows_within(below), y)
    } else {
        let max = rows_within(above);
        (max, above - tall(len.min(max)))
    }
}

/// A menu as wide as its widest row, `offset` from its title or item: a
/// submenu overlaps its parent by their border, so the two share one line.
/// A list longer than `max` rows shows its first ones, a separator and a
/// More submenu with the rest, cut the same way; the menu's top is at `top`
/// in a window `h` high, so its submenus can be cut to fit where they open.
fn menu<'a>(
    rows: &[&Row],
    offset: f32,
    max: usize,
    top: f32,
    h: f32,
) -> Menu<'a, Message, Theme, Renderer> {
    let (shown, rest) = if rows.len() > max {
        rows.split_at(max - 2)
    } else {
        (rows, &[][..])
    };
    let more = crate::tr!("toolbar", "menu-more");
    let mut width = shown.iter().map(|row| row.width()).fold(0.0, f32::max);
    if !rest.is_empty() {
        width = width.max(Row::Sub(more.clone(), Vec::new()).width());
    }
    let width = width + 2.0;
    // Each row's top, for where its submenu opens.
    let mut y = top + 1.0;
    let mut at = |row: &Row| {
        let here = y;
        y += match row {
            Row::Sep => km::MENU_SEPARATOR_H,
            _ => ENTRY_H,
        };
        here
    };
    let mut items: Vec<Item<'a, Message, Theme, Renderer>> = shown
        .iter()
        .map(|row| (at(row), row))
        .map(|(row_y, row)| match row {
            Row::Cmd {
                icon,
                label,
                tail,
                on_press,
            } => Item::new(entry(
                *icon,
                label.clone(),
                tail.clone(),
                on_press.as_deref().cloned(),
                false,
            )),
            Row::Sep => Item::new(idle(separator())),
            Row::Sub(label, rows) => {
                let (max, top) = place(row_y, rows.len(), h);
                Item::with_menu(
                    entry(None, label.clone(), String::new(), None, true),
                    menu(
                        &rows.iter().collect::<Vec<_>>(),
                        -crate::ui::icons::hairline(),
                        max,
                        top,
                        h,
                    ),
                )
            }
        })
        .collect();
    if !rest.is_empty() {
        items.push(Item::new(idle(separator())));
        let (max, top) = place(y + km::MENU_SEPARATOR_H, rest.len(), h);
        items.push(Item::with_menu(
            entry(None, more, String::new(), None, true),
            menu(rest, -crate::ui::icons::hairline(), max, top, h),
        ));
    }
    // The rows sit just inside the one-pixel border, with no room above the
    // first or below the last; the menu's edge lines up with its title.
    Menu::new(items)
        .width(width)
        .padding(crate::ui::icons::hairline())
        .offset(offset)
}

fn rows(
    items: &[cui::MenuItem],
    toolbars: &[(String, String)],
    shown: &[String],
    aliases: &rustc_hash::FxHashMap<String, Vec<String>>,
    diesel: &[(String, String)],
) -> Vec<Row> {
    items
        .iter()
        // An item OCS does not know is left out.
        .filter(|item| !matches!(item, cui::MenuItem::Kept(_)))
        .map(|item| match item {
            cui::MenuItem::Item(tool) => {
                let command = tool.command.as_str();
                // A command's aliases follow its shortcut; not those of a
                // line that answers prompts too.
                let own = (!command.contains(' '))
                    .then(|| aliases.get(command))
                    .flatten()
                    .map(|list| list.join(", "))
                    .unwrap_or_default();
                let tail = [tool.shortcut.as_str(), own.as_str()]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join("   ");
                let (label, ticked, greyed) = marked_title(&tool.title, diesel);
                Row::Cmd {
                    icon: if ticked {
                        Some(crate::icon_assets::CHECK)
                    } else {
                        item_icon(tool)
                    },
                    label,
                    tail,
                    on_press: (implemented(command) && !greyed)
                        .then(|| Box::new(Message::MenuCommand(command.to_string()))),
                }
            }
            cui::MenuItem::Separator | cui::MenuItem::Kept(_) => Row::Sep,
            // The toolbar list: a tick at each toolbar on show; an entry
            // shows or hides its toolbar.
            // A to Z, those that start with the same word bundled, as in
            // the toolbars' right-click menu.
            cui::MenuItem::Sub(sub) if sub.generated == "toolbars" => Row::Sub(
                shown_title(&sub.title),
                crate::ui::toolbars::menu::bundle(
                    toolbars
                        .iter()
                        // A toolbar's name has no mnemonic: its `&` stays.
                        .map(|(alias, title)| (alias.clone(), crate::t!(title).into_owned()))
                        .collect(),
                    &|alias, title| Row::Cmd {
                        icon: shown
                            .iter()
                            .any(|known| known.eq_ignore_ascii_case(&alias))
                            .then_some(crate::icon_assets::CHECK),
                        label: title,
                        tail: String::new(),
                        on_press: Some(Box::new(Message::Toolbars(
                            crate::ui::toolbars::Msg::ToggleShown(alias),
                        ))),
                    },
                    &Row::Sub,
                ),
            ),
            cui::MenuItem::Sub(sub) => Row::Sub(
                marked_title(&sub.title, diesel).0,
                rows(&sub.items, toolbars, shown, aliases, diesel),
            ),
        })
        .collect()
}

/// A menu item's picture: its own, else its command's ribbon icon.
fn item_icon(tool: &cui::Tool) -> Option<&'static [u8]> {
    match &tool.small {
        Some(image) => image.picture(),
        None => command_icon(&tool.command),
    }
}

/// The ribbon icon of the command a menu line starts.
fn command_icon(line: &str) -> Option<&'static [u8]> {
    let verb = cui::xml::macro_command(line)?;
    crate::ui::command_table::command_icon(verb.trim_start_matches('\''))
}

/// `content` with the plain pointer: a row that takes no click would let the
/// drawing's crosshair cursor show through the menu.
fn idle<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    mouse_area(content)
        .interaction(mouse::Interaction::Idle)
        .into()
}

/// A 22 px menu row: a 16 px icon column, the label, and the shortcut and
/// aliases right-aligned in muted text; a `submenu`'s row has an arrow
/// instead. Without `on_press` a command row is greyed out: OCS does not
/// have that command yet.
fn entry<'a>(
    icon: Option<&'static [u8]>,
    label: String,
    tail: String,
    on_press: Option<Message>,
    submenu: bool,
) -> Element<'a, Message> {
    let enabled = on_press.is_some() || submenu;
    let icon: Element<'a, Message> = match icon {
        Some(bytes) if enabled => crate::ui::icons::tool(bytes, ICON),
        Some(bytes) => crate::ui::icons::tool_disabled(bytes, ICON),
        None => Space::new().width(ICON).height(ICON).into(),
    };
    let tail: Element<'a, Message> = if submenu {
        crate::ui::icons::themed_arrow_right(ARROW)
    } else {
        text(tail)
            .size(TAIL_SIZE)
            .style(|theme: &Theme| text::Style {
                color: Some(chrome::muted(theme)),
            })
            .into()
    };
    let row = button(
        row![
            icon,
            text(label).size(LABEL_SIZE),
            Space::new().width(Fill),
            tail
        ]
        .spacing(ROW_SPACING)
        .align_y(iced::Center),
    )
    .style(move |theme: &Theme, status| entry_style(theme, status, submenu))
    .width(Fill)
    .height(ENTRY_H)
    .padding([0.0, ROW_PAD]);
    match on_press {
        Some(message) => row.on_press(message).into(),
        None => idle(row.into()),
    }
}

/// Rows light under the pointer; a submenu's row, which has no press of its
/// own, draws like an enabled one (the open submenu's row is lit by the bar's
/// path fill).
fn entry_style(theme: &Theme, status: button::Status, submenu: bool) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then(|| Background::Color(chrome::hover(theme))),
        text_color: if hovered {
            chrome::strong(theme)
        } else if submenu || status != button::Status::Disabled {
            chrome::text(theme)
        } else {
            chrome::muted(theme)
        },
        ..Default::default()
    }
}

/// The kit menu's separator line.
fn separator<'a>() -> Element<'a, Message> {
    crate::ui::kit::menu::entry(crate::ui::kit::menu::Item::Separator)
}

/// A menu title on the bar: `tab_text`, and `strong` on a `hover` fill
/// under the pointer.
struct Title<'a> {
    content: Element<'a, Message>,
}

impl<'a> Title<'a> {
    fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

impl<'a> Widget<Message, Theme, Renderer> for Title<'a> {
    /// Whether the pointer is on the title.
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<bool>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(false)
    }

    fn diff(&mut self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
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
        if let Event::Mouse(mouse::Event::CursorMoved { .. }) = event {
            // The fill follows the pointer onto and off the title.
            let hovered = cursor.is_over(layout.bounds());
            let state = tree.state.downcast_mut::<bool>();
            if *state != hovered {
                *state = hovered;
                shell.request_redraw();
            }
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let hovered = cursor.is_over(layout.bounds());
        if hovered {
            renderer::Renderer::fill_quad(
                renderer,
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(chrome::hover(theme)),
            );
        }
        let style = renderer::Style {
            text_color: if hovered {
                chrome::strong(theme)
            } else {
                chrome::tab_text(theme)
            },
        };
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &style,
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
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<Title<'a>> for Element<'a, Message> {
    fn from(title: Title<'a>) -> Self {
        Element::new(title)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_title_bar_menus_leave_the_rest_of_the_row_free() {
        use iced::Length;
        let aliases = rustc_hash::FxHashMap::default();
        let set = super::MenuSet::default();
        let context = || super::MenuContext {
            drawings: Vec::new(),
            aliases: &aliases,
            is_start: false,
            shown_toolbars: Vec::new(),
            set: &set,
            diesel: Vec::new(),
            room: 600.0,
        };
        // In the title bar the menus take their own width, so the rest of
        // the row still moves the window; the row of its own spans it.
        assert_eq!(
            super::view_inline(context()).as_widget().size().width,
            Length::Shrink
        );
        assert_eq!(
            super::view(context()).as_widget().size().width,
            Length::Fill
        );
    }

    #[test]
    fn the_menu_tree_has_every_menu_of_the_design() {
        let main = crate::ui::cui::main_cui();
        let titles: Vec<_> = main.menus.iter().map(|menu| menu.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "File",
                "Edit",
                "View",
                "Insert",
                "Format",
                "Tools",
                "Draw",
                "Dimension",
                "Modify",
                "Parametric",
                "Window",
                "Help"
            ]
        );
    }

    #[test]
    fn the_edit_menu_has_cut_with_base_point() {
        let rows = super::menu_rows(&super::MenuSet::default(), &Default::default(), &[], &[]);
        let main = crate::ui::cui::main_cui();
        let edit = main
            .menus
            .iter()
            .position(|m| m.alias == "mnEdit")
            .expect("Edit");
        assert!(rows[edit].iter().any(|row| matches!(
            row,
            super::Row::Cmd { label, tail, .. } if label == "Cut with Base Point" && tail.starts_with("Ctrl+Shift+X")
        )));
    }

    #[test]
    fn the_toolbars_submenu_lists_the_toolbars() {
        let rows = super::menu_rows(
            &super::MenuSet::default(),
            &Default::default(),
            &["TB_Draw".to_string()],
            &[],
        );
        let toolbars = rows
            .iter()
            .flatten()
            .find_map(|row| match row {
                super::Row::Sub(label, inner) if label == "Toolbars" => Some(inner),
                _ => None,
            })
            .expect("a Toolbars submenu");
        // Bundles of the same first word come first: Draw holds Draw and
        // Draw Order.
        assert!(toolbars.iter().any(|row| matches!(
            row,
            super::Row::Sub(label, inner) if label == "Draw"
                && inner.iter().any(|r| matches!(r, super::Row::Cmd { label, .. } if label == "Draw Order"))
        )));
        fn flat(rows: &[super::Row]) -> Vec<&super::Row> {
            rows.iter()
                .flat_map(|row| match row {
                    super::Row::Sub(_, inner) => flat(inner),
                    row => vec![row],
                })
                .collect()
        }
        let toolbars = flat(toolbars);
        // A tick at a toolbar on show, none at one hidden; each toggles.
        assert!(toolbars.iter().any(|row| matches!(
            row,
            super::Row::Cmd { label, icon: Some(_), on_press: Some(press), .. } if label == "Draw"
                && matches!(**press, crate::ui::message::Message::Toolbars(crate::ui::toolbars::Msg::ToggleShown(ref a)) if a == "TB_Draw")
        )));
        assert!(toolbars.iter().any(|row| matches!(
            row,
            super::Row::Cmd { label, icon: None, .. } if label == "Modify"
        )));
        // A flyout's toolbar is listed like any other.
        assert!(toolbars.iter().any(|row| matches!(
            row,
            super::Row::Cmd { label, .. } if label == "Circle"
        )));
    }

    /// A DIESEL label shows its value: `!.` ticks it, `~` greys it out; a
    /// value that could not be worked out leaves the DIESEL out.
    #[test]
    fn a_diesel_label_shows_its_value_and_marks() {
        let raw = "$(if,$(getvar,GRIDMODE),!.)&Grid";
        let value = |v: &str| vec![(raw.to_string(), v.to_string())];
        assert_eq!(
            super::marked_title(raw, &value("!.&Grid")),
            ("Grid".to_string(), true, false)
        );
        assert_eq!(
            super::marked_title(raw, &value("&Grid")),
            ("Grid".to_string(), false, false)
        );
        assert_eq!(
            super::marked_title(raw, &value("~!.&Grid")),
            ("Grid".to_string(), true, true)
        );
        assert_eq!(
            super::marked_title(raw, &value("$?")),
            ("Grid".to_string(), false, false)
        );
        let menus = vec![crate::ui::cui::Menu {
            items: vec![crate::ui::cui::MenuItem::Item(crate::ui::cui::Tool {
                title: raw.to_string(),
                ..Default::default()
            })],
            ..Default::default()
        }];
        assert_eq!(super::diesel_labels(&menus), vec![raw.to_string()]);
    }

    #[test]
    fn a_mnemonic_letter_opens_its_menu() {
        // Without one, the first letter.
        assert_eq!(
            super::menu_for_letter(&super::MenuSet::default(), 'f', false).map(|(i, _)| i),
            Some(0)
        );
        assert_eq!(super::shown_title("E&xport"), "Export");
        assert_eq!(super::shown_title("Save && Close"), "Save & Close");
    }

    /// The Start page keeps File, Window and Help of the shipped menus.
    #[test]
    fn the_start_page_keeps_file_window_and_help() {
        let kept: Vec<&str> = crate::ui::cui::main_cui()
            .menus
            .iter()
            .filter(|m| super::start_menu(m))
            .map(|m| m.alias.as_str())
            .collect();
        assert_eq!(kept, ["mnFile", "mnWindow", "mnHelp"]);
    }
}
