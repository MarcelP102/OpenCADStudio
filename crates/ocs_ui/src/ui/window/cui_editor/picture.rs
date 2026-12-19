//! "Tool Image": a command's picture, from the "…" by its Image property.
//! A built-in icon (searched for in a grid), a picture file (one, or a
//! small and a large one), 1 to 3 letters, or none (then its command's
//! icon shows, if it has one).

use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Background, Border, Element, Length, Theme};

use super::{msg, Msg};
use crate::ui::cui::{abbrev, Image};
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::chrome;
use crate::ui::style::form::field_style;
use crate::ui::style::kit_metrics as km;
use crate::ui::style::text as ui_text;

/// The window's width, its body's height, and the grid's cells.
const PICTURE_W: f32 = 640.0;
const BODY_H: f32 = 300.0;
const KINDS_W: f32 = 130.0;
const CELL_W: f32 = 116.0;
const CELL_H: f32 = 52.0;
const CELL_ICON: f32 = 24.0;
const COLUMNS: usize = 4;
/// The most icons the grid shows at once: a search narrows them down.
const MAX_SHOWN: usize = 200;
/// The grid's scrollable, scrolled to the picked icon when it opens.
pub const PIC_GRID_ID: &str = "cui-picture-grid";
/// The letters' preview, large.
const PREVIEW: f32 = 32.0;

/// What the picture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PicKind {
    Builtin,
    File,
    Text,
    None,
}

/// The window's working copy, for command `id`.
#[derive(Clone, Debug, PartialEq)]
pub struct PicDraft {
    pub id: String,
    pub kind: PicKind,
    /// The built-in icon picked (its name).
    pub builtin: Option<String>,
    pub search: String,
    /// A small and a large picture file (else one for both).
    pub two: bool,
    pub small: String,
    pub large: String,
    pub text: String,
    /// Opened from Add tool: OK and Cancel go back to it, OK with the
    /// picture in its Image field (one picture, for both sizes).
    pub back: Option<Box<super::Dialog>>,
    /// Opened for a split button's own picture: panel alias, row path and
    /// place in the row. OK gives the split its picture, not a command.
    pub split: Option<(String, Vec<usize>, usize)>,
    /// The icon the command shows without a picture of its own (its
    /// ribbon icon): picked when the window opens, and OK with it still
    /// picked gives the command no picture of its own.
    pub fallback: Option<String>,
    /// Why the last picture file picked was refused, shown on the
    /// picture page until another one is taken.
    pub refused: Option<String>,
}

/// An edit of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum PicEdit {
    Kind(PicKind),
    Pick(String),
    Search(String),
    Two(bool),
    Text(String),
    /// "…" by a file: pick the small or the `large` one.
    Browse(bool),
    Ok,
    Cancel,
}

impl PicDraft {
    /// The window for command `id`, showing its `small` and `large`
    /// pictures; without either, its `fallback` icon (the one it shows
    /// anyway) is picked.
    pub fn of(
        id: &str,
        small: Option<&Image>,
        large: Option<&Image>,
        fallback: Option<&str>,
    ) -> PicDraft {
        let mut draft = PicDraft {
            id: id.to_string(),
            kind: PicKind::None,
            builtin: None,
            search: String::new(),
            two: false,
            small: String::new(),
            large: String::new(),
            text: String::new(),
            back: None,
            split: None,
            fallback: None,
            refused: None,
        };
        match small.or(large) {
            Some(Image::Builtin(name)) => {
                draft.kind = PicKind::Builtin;
                draft.builtin = Some(name.clone());
            }
            Some(Image::File(file)) => {
                draft.kind = PicKind::File;
                draft.small = file.clone();
                if let Some(Image::File(big)) = large {
                    draft.two = big != file;
                    draft.large = big.clone();
                }
            }
            Some(Image::Text(letters)) => {
                draft.kind = PicKind::Text;
                draft.text = letters.clone();
            }
            Some(Image::Glyph(glyph)) => {
                draft.kind = PicKind::Text;
                draft.text = glyph.clone();
            }
            None => {
                if let Some(name) = fallback {
                    draft.kind = PicKind::Builtin;
                    draft.builtin = Some(name.to_string());
                    draft.fallback = Some(name.to_string());
                }
            }
        }
        draft
    }

    /// The window for a new tool's Image field (`image`, as typed),
    /// going back to `back` after.
    pub fn for_new_tool(image: &str, back: super::Dialog) -> PicDraft {
        let image = Image::from_attr(image.trim());
        let mut draft = PicDraft::of("", image.as_ref(), image.as_ref(), None);
        draft.back = Some(Box::new(back));
        draft
    }

    /// Apply every edit but Browse and OK (the caller's).
    pub fn apply(&mut self, edit: PicEdit) {
        match edit {
            PicEdit::Kind(kind) => self.kind = kind,
            PicEdit::Pick(name) => self.builtin = Some(name),
            PicEdit::Search(text) => self.search = text,
            PicEdit::Two(on) => self.two = on,
            PicEdit::Text(text) => self.text = abbrev::clean(&text),
            PicEdit::Browse(_) | PicEdit::Ok | PicEdit::Cancel => {}
        }
    }

    /// A picture file was picked (kept as `file`) for the small or the
    /// `large` one; in one-file mode it is both.
    pub fn take_file(&mut self, large: bool, file: String) {
        self.refused = None;
        if large && self.two && self.back.is_none() {
            self.large = file;
        } else {
            self.small = file;
        }
    }

    /// The small and large pictures OK gives; `None` when not ready (a
    /// file or letters missing).
    pub fn images(&self) -> Option<(Option<Image>, Option<Image>)> {
        match self.kind {
            PicKind::Builtin => {
                if self.builtin.is_some() && self.builtin == self.fallback {
                    return Some((None, None));
                }
                let image = Image::Builtin(self.builtin.clone()?);
                Some((Some(image.clone()), Some(image)))
            }
            PicKind::File => {
                let two = self.two && self.back.is_none();
                if self.small.is_empty() || (two && self.large.is_empty()) {
                    return None;
                }
                let large = if two { &self.large } else { &self.small };
                Some((
                    Some(Image::File(self.small.clone())),
                    Some(Image::File(large.clone())),
                ))
            }
            PicKind::Text => {
                if self.text.is_empty() {
                    return None;
                }
                let image = Image::Text(self.text.clone());
                Some((Some(image.clone()), Some(image)))
            }
            PicKind::None => Some((None, None)),
        }
    }
}

fn edit(e: PicEdit) -> Message {
    msg(Msg::Pic(e))
}

/// The built-in icons whose name has `search` in it, A to Z, at most
/// [`MAX_SHOWN`], and the `picked` one among them even past that; and
/// whether there were more.
pub fn found(search: &str, picked: Option<&str>) -> (Vec<&'static str>, bool) {
    let needle = search.trim().to_lowercase();
    let hit = |name: &str| needle.is_empty() || name.to_lowercase().contains(&needle);
    let mut names = crate::ui::icons::ICON_NAMES
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| hit(name));
    let mut shown: Vec<&'static str> = names.by_ref().take(MAX_SHOWN).collect();
    let more = names.next().is_some();
    if more {
        let past = crate::ui::icons::ICON_NAMES
            .iter()
            .map(|(name, _)| *name)
            .find(|name| picked == Some(*name) && hit(name));
        if let Some(name) = past.filter(|name| !shown.contains(name)) {
            shown.push(name);
        }
    }
    (shown, more)
}

/// The window.
pub fn view<'a>(draft: &PicDraft) -> Element<'a, Message> {
    let kinds = container(column![
        text(crate::tr!("cui", "pic-image"))
            .size(ui_text::UI)
            .style(|theme: &Theme| text::Style {
                color: Some(chrome::muted(theme)),
            }),
        kit::form::radio(
            crate::tr!("cui", "pic-builtin"),
            draft.kind == PicKind::Builtin,
            edit(PicEdit::Kind(PicKind::Builtin)),
        ),
        kit::form::radio(
            crate::tr!("cui", "pic-file"),
            draft.kind == PicKind::File,
            edit(PicEdit::Kind(PicKind::File)),
        ),
        kit::form::radio(
            crate::tr!("cui", "pic-text"),
            draft.kind == PicKind::Text,
            edit(PicEdit::Kind(PicKind::Text)),
        ),
        kit::form::radio(
            crate::tr!("cui", "pic-none"),
            draft.kind == PicKind::None,
            edit(PicEdit::Kind(PicKind::None)),
        ),
    ])
    .width(Length::Fixed(KINDS_W))
    .height(Length::Fill)
    .padding(km::line())
    .style(super::well_style);
    let body = match draft.kind {
        PicKind::Builtin => builtin_view(draft),
        PicKind::File => file_view(draft),
        PicKind::Text => text_view(draft),
        PicKind::None => kit::form::hint(crate::tr!("cui", "pic-none-hint"), false),
    };
    let content = row![
        kinds,
        container(body).width(Length::Fill).height(Length::Fill)
    ]
    .spacing(km::FORM_ROW_GAP)
    .height(Length::Fixed(BODY_H));
    let ready = draft.images().is_some();
    kit::form::popover_w(
        crate::tr!("cui", "pic-title"),
        edit(PicEdit::Cancel),
        kit::form::rows(vec![content.into()]),
        Some(kit::form::footer(vec![
            kit::form::button_enabled(crate::tr!("cui", "ok"), edit(PicEdit::Ok), ready),
            kit::form::button(crate::tr!("cui", "cancel"), edit(PicEdit::Cancel)),
        ])),
        PICTURE_W,
        Some(msg(Msg::DialogGrab)),
    )
}

/// A search box over a grid of the built-in icons with their names.
fn builtin_view<'a>(draft: &PicDraft) -> Element<'a, Message> {
    let (names, more) = found(&draft.search, draft.builtin.as_deref());
    let cells: Vec<Element<'a, Message>> = names
        .into_iter()
        .map(|name| cell(name, draft.builtin.as_deref() == Some(name)))
        .collect();
    let mut grid = column![].spacing(km::FORM_TILE_GAP);
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        let line: Vec<Element<'a, Message>> = cells.by_ref().take(COLUMNS).collect();
        grid = grid.push(row(line).spacing(km::FORM_TILE_GAP));
    }
    let mut parts: Vec<Element<'a, Message>> = vec![
        kit::search_field(&crate::tr!("cui", "search"), &draft.search, |s| {
            edit(PicEdit::Search(s))
        })
        .into(),
        container(
            scrollable(container(grid).padding(km::line()))
                .id(iced::widget::Id::new(PIC_GRID_ID))
                .height(Length::Fill),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .style(super::well_style)
        .into(),
    ];
    if more {
        parts.push(kit::form::hint(
            crate::tr!("cui", "pic-more", shown = MAX_SHOWN as i64),
            false,
        ));
    }
    column(parts).spacing(km::FORM_ROW_GAP).into()
}

/// A built-in icon's cell: the icon over its name; the picked one lit.
fn cell<'a>(name: &'static str, on: bool) -> Element<'a, Message> {
    let picture = crate::ui::icons::builtin_icon(name)
        .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon);
    let leaf = name.rsplit('/').next().unwrap_or(name);
    let tile = button(
        column![
            crate::ui::icons::tool(picture, CELL_ICON),
            kit::one_line_middle(text(leaf.to_string()))
                .size(ui_text::UI)
                .width(Length::Fill)
                .center(),
        ]
        .align_x(iced::Center)
        .spacing(2),
    )
    .on_press(edit(PicEdit::Pick(name.to_string())))
    .width(Length::Fixed(CELL_W))
    .height(Length::Fixed(CELL_H))
    .padding(2)
    .style(move |theme: &Theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let fill = if on {
            Some(
                chrome::accent(theme).scale_alpha(if chrome::is_dark(theme) {
                    km::FORM_TILE_FILL_DARK
                } else {
                    km::FORM_TILE_FILL_LIGHT
                }),
            )
        } else if hovered {
            Some(chrome::hover(theme))
        } else {
            None
        };
        button::Style {
            background: fill.map(Background::Color),
            text_color: chrome::text(theme),
            border: Border {
                color: if on {
                    chrome::accent(theme)
                } else {
                    iced::Color::TRANSPARENT
                },
                width: km::line(),
                radius: 0.0.into(),
            },
            ..Default::default()
        }
    });
    // The picked one is found to scroll it into view.
    let mut tile = container(tile);
    if on {
        tile = tile.id(kit::picked_row_id());
    }
    tile.into()
}

/// One picture file for both sizes, or a small and a large one, each with
/// its preview and "…".
fn file_view<'a>(draft: &PicDraft) -> Element<'a, Message> {
    let refused = || draft.refused.clone().map(|why| kit::form::hint(why, true));
    if draft.back.is_some() {
        let mut parts = vec![file_row(&draft.small, false)];
        parts.extend(refused());
        if cfg!(target_arch = "wasm32") {
            parts.push(kit::form::hint(crate::tr!("cui", "pic-no-files"), true));
        }
        return column(parts).spacing(km::FORM_ROW_GAP).into();
    }
    let mut parts: Vec<Element<'a, Message>> = vec![
        kit::form::radio(
            crate::tr!("cui", "pic-one-file"),
            !draft.two,
            edit(PicEdit::Two(false)),
        ),
        kit::form::radio(
            crate::tr!("cui", "pic-two-files"),
            draft.two,
            edit(PicEdit::Two(true)),
        ),
    ];
    if draft.two {
        parts.push(kit::form::hint(crate::tr!("cui", "pic-small"), false));
        parts.push(file_row(&draft.small, false));
        parts.push(kit::form::hint(crate::tr!("cui", "pic-large"), false));
        parts.push(file_row(&draft.large, true));
    } else {
        parts.push(file_row(&draft.small, false));
    }
    parts.extend(refused());
    if cfg!(target_arch = "wasm32") {
        parts.push(kit::form::hint(crate::tr!("cui", "pic-no-files"), true));
    }
    column(parts).spacing(km::FORM_ROW_GAP).into()
}

/// A picture file's row: its preview, its name, and "…" to pick one.
fn file_row<'a>(file: &str, large: bool) -> Element<'a, Message> {
    let preview: Element<'a, Message> = match crate::ui::user_commands::art_for_picture(file) {
        Some(bytes) if !file.is_empty() => crate::ui::icons::tool(bytes, km::ROW_ICON),
        _ => Space::new().width(km::ROW_ICON).height(km::ROW_ICON).into(),
    };
    let mut line = row![
        preview,
        text_input("", file)
            .size(ui_text::UI)
            .padding([2, 6])
            .style(field_style)
            .width(Length::Fill),
    ]
    .spacing(km::FORM_BUTTON_GAP)
    .align_y(iced::Center);
    if !cfg!(target_arch = "wasm32") {
        line = line.push(kit::form::button("…", edit(PicEdit::Browse(large))));
    }
    line.into()
}

/// The letters typed, and how they look small and large.
fn text_view<'a>(draft: &PicDraft) -> Element<'a, Message> {
    let preview: Element<'a, Message> = match abbrev::picture(&draft.text) {
        Some(bytes) => row![
            crate::ui::icons::tool(bytes, km::ROW_ICON),
            crate::ui::icons::tool(bytes, PREVIEW),
        ]
        .spacing(km::FORM_ROW_GAP)
        .align_y(iced::Center)
        .into(),
        None => Space::new().height(PREVIEW).into(),
    };
    column![
        kit::form::row(
            crate::tr!("cui", "pic-text-field"),
            text_input("", &draft.text)
                .on_input(|t| edit(PicEdit::Text(t)))
                .size(ui_text::UI)
                .padding([2, 6])
                .style(field_style)
                .into(),
        ),
        kit::form::hint(crate::tr!("cui", "pic-text-hint"), false),
        container(preview).padding(km::line()),
    ]
    .spacing(km::FORM_ROW_GAP)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window opens on the command's picture, and OK gives the small
    /// and large pictures of the kind chosen; a file or letters missing
    /// hold OK back.
    #[test]
    fn the_kind_chosen_gives_both_pictures() {
        let small = Image::File("a.png".into());
        let large = Image::File("b.png".into());
        let mut draft = PicDraft::of("cmd", Some(&small), Some(&large), None);
        assert_eq!((draft.kind, draft.two), (PicKind::File, true));
        assert_eq!(draft.images(), Some((Some(small.clone()), Some(large))));
        draft.apply(PicEdit::Two(false));
        assert_eq!(draft.images(), Some((Some(small.clone()), Some(small))));
        draft.apply(PicEdit::Kind(PicKind::Text));
        assert_eq!(draft.images(), None);
        draft.apply(PicEdit::Text("lol!".into()));
        assert_eq!(draft.text, "LOL");
        let lol = Image::Text("LOL".into());
        assert_eq!(draft.images(), Some((Some(lol.clone()), Some(lol))));
        draft.apply(PicEdit::Kind(PicKind::Builtin));
        assert_eq!(draft.images(), None);
        draft.apply(PicEdit::Pick("draw/line".into()));
        assert!(matches!(draft.images(), Some((Some(Image::Builtin(_)), _))));
        draft.apply(PicEdit::Kind(PicKind::None));
        assert_eq!(draft.images(), Some((None, None)));
        // Was `a_picked_file_goes_to_its_size`.
        {
            let mut draft = PicDraft::of("cmd", None, None, None);
            draft.take_file(true, "x.png".into());
            assert_eq!((draft.small.as_str(), draft.large.as_str()), ("x.png", ""));
            draft.apply(PicEdit::Two(true));
            draft.take_file(true, "y.png".into());
            assert_eq!(draft.large, "y.png");
        }
    }

    /// A command without a picture of its own opens on the icon it shows
    /// anyway, picked and in the grid even past the most shown; OK with it
    /// still picked leaves the command without a picture of its own, and
    /// another icon picked replaces it.
    #[test]
    fn a_command_without_a_picture_opens_on_its_own_icon() {
        let last = crate::ui::icons::ICON_NAMES.last().unwrap().0;
        let mut draft = PicDraft::of("cmd", None, None, Some(last));
        assert_eq!(draft.kind, PicKind::Builtin);
        assert_eq!(draft.builtin.as_deref(), Some(last));
        assert!(found("", draft.builtin.as_deref()).0.contains(&last));
        assert_eq!(draft.images(), Some((None, None)));
        draft.apply(PicEdit::Pick("draw/line".into()));
        let line = Image::Builtin("draw/line".into());
        assert_eq!(draft.images(), Some((Some(line.clone()), Some(line))));
        // A picture of its own wins over the fallback.
        let own = Image::Builtin("draw/circle".into());
        let draft = PicDraft::of("cmd", Some(&own), Some(&own), Some(last));
        assert_eq!(draft.builtin.as_deref(), Some("draw/circle"));
        assert_eq!(draft.images(), Some((Some(own.clone()), Some(own))));
    }
}
