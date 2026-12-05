//! The user's own ribbon panels, drawn from their customization data
//! ([`crate::ui::cui::ribbon`]): rows of buttons in five styles, flyouts,
//! the ribbon's lists, sub-panels, a slideout and a dialog launcher.
//!
//! Everything here is owned data: nothing is leaked to the `'static` the
//! shipped panels' types want. A slideout, a flyout's list and a folded
//! panel open as the ribbon's dropdowns do, under ids with the prefixes
//! below.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Element, Fill, Length, Padding, Theme};

use super::collapse::{Level, Panel};
use super::widgets::{
    automatic_large_button, make_icon, tool_btn_style, ARROW_W, LARGE_H, LARGE_ICON, LABEL_SIZE,
    PANEL_TITLE_H, PANEL_TITLE_SIZE, ROW_GAP, ROW_H, SMALL_ICON, SMALL_W,
};
use super::{dropdown_backdrop, position_ribbon_dropdown, Ribbon};
use crate::modules::IconKind;
use crate::ui::cui::ribbon::{ButtonStyle, FlyoutDef, PanelItem, PanelRow, RibbonPanelDef};
use crate::ui::cui::{ControlKind, Tool};
use crate::ui::message::Message;
use crate::ui::messages::PanelsMsg;
use crate::ui::ribbon::RibbonMsg;
use crate::ui::style::{chrome, ribbon_metrics as metrics, text as ui_text};
use crate::ui::wrap_bar::{recent_bounds, PosReport};

/// The open slideout of a panel: `uslide:<panel>`.
pub(super) const SLIDE: &str = "uslide:";
/// The open list of a flyout: `ufly:<panel>/<flyout>`.
pub(super) const FLY: &str = "ufly:";
/// The open folded panel: `ufold:<panel>`.
pub(super) const FOLD: &str = "ufold:";

/// Width of a list control in a panel row.
const CONTROL_W: f32 = 160.0;
/// Width of the layer list in a panel row.
const LAYER_CONTROL_W: f32 = 200.0;
/// Width of a flyout's list.
const FLY_LIST_W: f32 = 200.0;

/// The id of the module of the user's tab `alias`.
pub fn tab_module_id(alias: &str) -> String {
    format!("user:{alias}")
}

/// The anchor of panel `alias`'s body, which its slideout opens under.
fn body_id(alias: &str) -> String {
    format!("upanel:{alias}")
}

/// The anchor of panel `alias`'s folded button.
fn fold_id(alias: &str) -> String {
    format!("ufoldbtn:{alias}")
}

/// Where the key tip of panel `alias`'s folded button shows.
pub(super) fn fold_anchor(alias: &str) -> String {
    fold_id(alias)
}

/// Where the key tip of tool `id` of panel `alias` shows.
pub(super) fn tool_anchor(alias: &str, id: &str) -> String {
    format!("utool:{alias}/{id}")
}

/// A tool's picture at `size`: its own, else its command's ribbon icon,
/// else a plain one.
fn icon_of(tool: &Tool, large: bool) -> IconKind {
    let image = if large {
        tool.large.as_ref().or(tool.small.as_ref())
    } else {
        tool.small.as_ref()
    };
    let bytes = match image {
        Some(crate::ui::cui::Image::Builtin(name)) => crate::ui::icons::builtin_icon(name),
        Some(crate::ui::cui::Image::File(_)) => None,
        None => crate::modules::registry::command_icon(command_verb(&tool.command)),
    };
    IconKind::Svg(bytes.unwrap_or_else(crate::ui::toolbars::button::placeholder_icon))
}

/// The command a macro starts: `^C^C_LINE 0,0` gives `LINE`.
pub fn command_verb(command: &str) -> &str {
    let mut line = command.trim();
    while let Some(rest) = line.strip_prefix("^C").or_else(|| line.strip_prefix("^c")) {
        line = rest.trim_start();
    }
    line.trim_start_matches(['_', '.'])
        .split_whitespace()
        .next()
        .unwrap_or("")
}

/// A tool's shown name: its title, else its command's ribbon label, else
/// its command.
pub fn tool_label(tool: &Tool) -> String {
    if !tool.title.trim().is_empty() {
        return crate::ui::toolbars::button::title(&tool.title);
    }
    let verb = command_verb(&tool.command).to_ascii_uppercase();
    match crate::modules::registry::ribbon_commands().get(&verb) {
        Some((label, _)) => crate::t!(label).replace('\n', " "),
        None => tool.command.trim().to_string(),
    }
}

fn tip(tool: &Tool) -> String {
    let label = tool_label(tool);
    if tool.help.trim().is_empty() {
        format!("{label} ({})", command_verb(&tool.command).to_ascii_uppercase())
    } else {
        format!("{label}\n{}", tool.help.trim())
    }
}

fn run(tool: &Tool) -> Message {
    crate::ui::toolbars::button::run_message(&tool.command, &tool.command)
}

fn with_tip<'a>(content: impl Into<Element<'a, Message>>, tip: String) -> Element<'a, Message> {
    crate::ui::kit::tooltip_gap(
        content,
        tip,
        iced::widget::tooltip::Position::Bottom,
        metrics::TIP_GAP,
    )
}

/// What the panel's buttons look like at the current width: `compact`
/// draws large buttons small.
#[derive(Clone, Copy)]
struct Look {
    compact: bool,
    /// Whether this is the CUI window's preview: nothing in it runs.
    preview: bool,
}

impl Look {
    fn style(self, style: ButtonStyle) -> ButtonStyle {
        if !self.compact {
            return style;
        }
        match style {
            ButtonStyle::LargeVertical | ButtonStyle::LargeHorizontal => ButtonStyle::SmallWithText,
            ButtonStyle::LargeWithoutText => ButtonStyle::SmallWithoutText,
            small => small,
        }
    }

    fn press(self, message: Message) -> Option<Message> {
        (!self.preview).then_some(message)
    }
}

/// A button for `tool` in `style`, with `trail` after its face (a flyout's
/// arrow).
fn tool_button<'a>(tool: &Tool, style: ButtonStyle, label: String, look: Look) -> Element<'a, Message> {
    let press = look.press(run(tool));
    let tip_text = tip(tool);
    let element: Element<'a, Message> = match style {
        ButtonStyle::LargeVertical | ButtonStyle::LargeWithoutText => {
            let mut content = column![container(make_icon(icon_of(tool, true), LARGE_ICON))
                .width(Fill)
                .height(LARGE_ICON)
                .align_x(iced::Center)]
            .align_x(iced::Center)
            .spacing(2)
            .width(Fill);
            if style.has_text() {
                content = content.push(
                    text(label.clone())
                        .size(LABEL_SIZE)
                        .width(Fill)
                        .align_x(iced::Center)
                        .wrapping(iced::widget::text::Wrapping::Word),
                );
            }
            let btn = button(content)
                .on_press_maybe(press)
                .style(move |theme: &Theme, status| tool_btn_style(theme, false, status))
                .width(Fill)
                .height(Length::Fixed(LARGE_H))
                .padding(Padding {
                    top: metrics::LARGE_PAD_TOP,
                    right: 4.0,
                    bottom: 0.0,
                    left: 4.0,
                });
            if style.has_text() {
                automatic_large_button(label, btn.into())
            } else {
                btn.width(Length::Fixed(LARGE_ICON + 12.0)).into()
            }
        }
        ButtonStyle::LargeHorizontal => button(
            row![
                make_icon(icon_of(tool, true), LARGE_ICON),
                text(label).size(LABEL_SIZE)
            ]
            .spacing(metrics::LABEL_GAP)
            .align_y(iced::Center),
        )
        .on_press_maybe(press)
        .style(move |theme: &Theme, status| tool_btn_style(theme, false, status))
        .height(Length::Fixed(LARGE_H))
        .padding([0.0, 4.0])
        .into(),
        ButtonStyle::SmallWithText => button(
            row![
                make_icon(icon_of(tool, false), SMALL_ICON),
                text(label)
                    .size(LABEL_SIZE)
                    .wrapping(iced::widget::text::Wrapping::None)
            ]
            .spacing(metrics::LABEL_GAP)
            .align_y(iced::Center),
        )
        .on_press_maybe(press)
        .style(move |theme: &Theme, status| tool_btn_style(theme, false, status))
        .height(ROW_H)
        .padding(Padding {
            top: 0.0,
            right: metrics::LABEL_PAD_RIGHT,
            bottom: 0.0,
            left: metrics::SMALL_PAD,
        })
        .into(),
        ButtonStyle::SmallWithoutText => button(make_icon(icon_of(tool, false), SMALL_ICON))
            .on_press_maybe(press)
            .style(move |theme: &Theme, status| tool_btn_style(theme, false, status))
            .width(SMALL_W)
            .height(ROW_H)
            .padding(metrics::SMALL_PAD)
            .into(),
    };
    with_tip(element, tip_text)
}

impl Ribbon {
    /// The tool a flyout's face runs: the last one picked from it when it
    /// follows, else its first.
    fn user_flyout_face<'s>(&self, flyout: &'s FlyoutDef) -> Option<&'s Tool> {
        let last = flyout
            .follow_last
            .then(|| self.user_last.get(&flyout.id))
            .flatten();
        last.and_then(|id| flyout.tools.iter().find(|tool| &tool.id == id))
            .or_else(|| flyout.tools.first())
    }

    fn user_flyout<'a>(&self, panel: &str, flyout: &FlyoutDef, look: Look) -> Element<'a, Message> {
        let style = look.style(flyout.style);
        let Some(face) = self.user_flyout_face(flyout) else {
            return Space::new().width(0).height(0).into();
        };
        let label = if flyout.show_label && !flyout.title.trim().is_empty() {
            crate::ui::toolbars::button::title(&flyout.title)
        } else {
            tool_label(face)
        };
        let id = format!("{FLY}{panel}/{}", flyout.id);
        let open = self.open_dropdown.as_deref() == Some(id.as_str());
        let arrow = button(
            container(crate::ui::icons::dropdown_arrow())
                .center_x(Fill)
                .center_y(Fill),
        )
        .on_press_maybe(look.press(Message::Panels(PanelsMsg::ToggleRibbonDropdown(id.clone()))))
        .style(move |theme: &Theme, status| tool_btn_style(theme, open, status))
        .padding(0);
        let face = tool_button(face, style, label, look);
        let element: Element<'a, Message> = if style.is_large() {
            column![face, arrow.width(Fill).height(ROW_H / 2.0 + 2.0)]
                .width(Length::Shrink)
                .into()
        } else {
            row![face, arrow.width(ARROW_W).height(ROW_H)]
                .height(if style == ButtonStyle::LargeHorizontal {
                    Length::Fixed(LARGE_H)
                } else {
                    Length::Shrink
                })
                .into()
        };
        PosReport::owned(id, element).into()
    }

    fn user_control<'a>(&'a self, panel: &str, kind: ControlKind, look: Look) -> Element<'a, Message> {
        use crate::ui::toolbars::controls::ribbon_list;
        let width = if kind == ControlKind::Layer {
            LAYER_CONTROL_W
        } else {
            CONTROL_W
        };
        let element = match ribbon_list(kind) {
            Some(list) => self.toolbar_list(list, &format!("ribbon-{panel}"), width, false),
            None => {
                // Lists that read the drawing's state of their own (views,
                // UCSs, workspaces, scales, history) run their command.
                let tool = Tool {
                    title: crate::ui::window::cui_editor::control_name(kind),
                    command: control_command(kind).to_string(),
                    ..Tool::default()
                };
                let label = tool_label(&tool);
                tool_button(&tool, ButtonStyle::SmallWithText, label, look)
            }
        };
        container(element).center_y(Length::Fixed(ROW_H)).into()
    }

    fn user_item<'a>(&'a self, panel: &str, item: &PanelItem, look: Look) -> Element<'a, Message> {
        match item {
            PanelItem::Button { tool, style } => {
                let anchor = tool_anchor(panel, &tool.id);
                super::keytips::anchor_with(
                    move || anchor,
                    tool_button(tool, look.style(*style), tool_label(tool), look),
                )
            }
            PanelItem::Flyout(flyout) => self.user_flyout(panel, flyout, look),
            PanelItem::Control(kind) => self.user_control(panel, *kind, look),
            PanelItem::SubPanel(rows) => column(rows.iter().map(|sub| self.user_row(panel, sub, look)))
                .spacing(ROW_GAP)
                .into(),
        }
    }

    fn user_row<'a>(&'a self, panel: &str, panel_row: &PanelRow, look: Look) -> Element<'a, Message> {
        row(panel_row.items.iter().map(|item| self.user_item(panel, item, look)))
            .spacing(2)
            .align_y(iced::Top)
            .into()
    }

    /// `rows` stacked as the panel's tool area.
    fn user_rows<'a>(&'a self, panel: &str, rows: &[PanelRow], look: Look) -> Element<'a, Message> {
        if rows.is_empty() {
            return Space::new().width(SMALL_W).height(ROW_H).into();
        }
        column(rows.iter().map(|r| self.user_row(panel, r, look)))
            .spacing(ROW_GAP)
            .into()
    }

    /// The panel at full size (`compact` false) or with its large buttons
    /// small, in its frame with the title strip.
    fn user_body<'a>(&'a self, def: &'a RibbonPanelDef, look: Look) -> Element<'a, Message> {
        let tools = container(self.user_rows(&def.alias, def.main_rows(), look))
            .padding(Padding {
                top: metrics::CONTENT_PAD_TOP,
                right: metrics::CONTENT_PAD_SIDE,
                bottom: metrics::CONTENT_PAD_BOTTOM,
                left: metrics::CONTENT_PAD_SIDE,
            })
            .height(metrics::CONTENT_H);
        let titled = self.layout.show_panel_titles || look.preview;
        let strip_h = if titled {
            PANEL_TITLE_H
        } else {
            metrics::THIN_STRIP_H
        };
        let slide_id = format!("{SLIDE}{}", def.alias);
        let open = self.open_dropdown.as_deref() == Some(slide_id.as_str());
        let has_slideout = !def.slideout_rows().is_empty();
        let mut title = row![].spacing(4).align_y(iced::Center);
        if titled {
            title = title.push(
                text(crate::ui::toolbars::button::title(&def.title))
                    .size(PANEL_TITLE_SIZE)
                    .wrapping(iced::widget::text::Wrapping::None),
            );
        }
        if has_slideout {
            title = title.push(if open || look.preview {
                crate::ui::icons::dropup_arrow()
            } else {
                crate::ui::icons::dropdown_arrow()
            });
        }
        let launcher = def.launcher.as_ref().map(|command| launcher(command, strip_h, look));
        let side = if launcher.is_some() {
            metrics::LAUNCHER_W + 2.0
        } else {
            4.0
        };
        let title: Element<'a, Message> = container(title)
            .height(strip_h)
            .center_y(strip_h)
            .padding([0.0, side])
            .into();
        let frame = super::panel_frame::PanelFrame::new(tools.into(), strip_h, launcher)
            .title(Some(title))
            .lit(open)
            .on_press(
                has_slideout
                    .then(|| look.press(Message::Panels(PanelsMsg::ToggleRibbonDropdown(slide_id))))
                    .flatten(),
            );
        // While its slideout is open the panel is lit like it, as a
        // shipped panel is.
        let frame = container(frame).style(move |theme: &Theme| container::Style {
            background: open.then(|| iced::Background::Color(chrome::open_panel(theme))),
            ..Default::default()
        });
        if look.preview {
            return frame.into();
        }
        PosReport::owned(body_id(&def.alias), frame).into()
    }

    /// A slideout as the ribbon draws one under its panel: the extra rows,
    /// then a footer with the panel's title and ▴ (which closes it) and its
    /// launcher, `width` wide.
    fn user_slideout<'a>(
        &'a self,
        def: &'a RibbonPanelDef,
        look: Look,
        width: Length,
    ) -> Element<'a, Message> {
        const SIDE: f32 = 20.0;
        let rows = container(self.user_rows(&def.alias, def.slideout_rows(), look))
            .padding(metrics::CONTENT_PAD_SIDE)
            .width(Fill);
        let slide_id = format!("{SLIDE}{}", def.alias);
        let title = button(
            row![
                text(crate::ui::toolbars::button::title(&def.title)).size(PANEL_TITLE_SIZE),
                crate::ui::icons::dropup_arrow()
            ]
            .spacing(4)
            .align_y(iced::Center),
        )
        .on_press_maybe(look.press(Message::Panels(PanelsMsg::ToggleRibbonDropdown(slide_id))))
        .style(|theme: &Theme, status| button::Style {
            text_color: chrome::strong(theme),
            ..tool_btn_style(theme, false, status)
        })
        .padding([0, 4]);
        let corner: Element<'a, Message> = match &def.launcher {
            Some(command) => launcher(command, super::draw_panel::FOOTER_H, look),
            None => Space::new().width(SIDE).into(),
        };
        let footer = container(
            row![
                Space::new().width(SIDE),
                Space::new().width(Fill),
                title,
                Space::new().width(Fill),
                corner
            ]
            .align_y(iced::Center)
            .padding([0, 3]),
        )
        .center_y(super::draw_panel::FOOTER_H)
        .width(Fill)
        .style(|theme: &Theme| container::Style {
            background: Some(iced::Background::Color(chrome::hover(theme))),
            ..Default::default()
        });
        // Outlined on the sides and the bottom: at the top it continues the
        // panel.
        let line = crate::ui::icons::hairline();
        container(
            container(column![rows, footer])
                .width(Fill)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(chrome::open_panel(theme))),
                    ..Default::default()
                }),
        )
        .width(width)
        .padding(Padding {
            top: 0.0,
            right: line,
            bottom: line,
            left: line,
        })
        .style(|theme: &Theme| container::Style {
            background: Some(iced::Background::Color(chrome::page(theme))),
            ..Default::default()
        })
        .into()
    }

    /// The folded panel: its first tool's picture, its title and ▾, which
    /// open the panel under it.
    fn user_folded<'a>(&'a self, def: &'a RibbonPanelDef, tight: bool) -> Element<'a, Message> {
        let id = format!("{FOLD}{}", def.alias);
        let open = self.open_dropdown.as_deref() == Some(id.as_str());
        let icon = def
            .tools()
            .first()
            .map(|tool| make_icon(icon_of(tool, true), LARGE_ICON))
            .unwrap_or_else(|| Space::new().width(LARGE_ICON).height(LARGE_ICON).into());
        let title = crate::ui::toolbars::button::title(&def.title);
        let content = column![
            icon,
            text(title.clone()).size(PANEL_TITLE_SIZE).wrapping(if tight {
                iced::widget::text::Wrapping::Word
            } else {
                iced::widget::text::Wrapping::None
            }),
            crate::ui::icons::dropdown_arrow()
        ]
        .align_x(iced::Center)
        .spacing(metrics::GAP);
        let height = if self.layout.show_panel_titles {
            metrics::COLLAPSED_H
        } else {
            metrics::COLLAPSED_UNTITLED_H
        };
        let face = button(content)
            .on_press(Message::Panels(PanelsMsg::ToggleRibbonDropdown(id)))
            .style(move |theme: &Theme, status| tool_btn_style(theme, open, status))
            .height(height)
            .padding(Padding {
                top: metrics::LARGE_PAD_TOP,
                ..Padding::from([0.0, metrics::CONTENT_PAD_SIDE])
            });
        PosReport::owned(fold_id(&def.alias), face).into()
    }

    /// Panel `def` as the tool area lays it out, in its four widths.
    pub(super) fn user_panel<'a>(&'a self, def: &'a RibbonPanelDef) -> Panel<'a> {
        Panel::deferred(def.alias.clone(), move |level| match level {
            Level::Full => self.user_body(
                def,
                Look {
                    compact: false,
                    preview: false,
                },
            ),
            Level::Compact => self.user_body(
                def,
                Look {
                    compact: true,
                    preview: false,
                },
            ),
            Level::Collapsed => self.user_folded(def, false),
            Level::Tight => self.user_folded(def, true),
        })
    }

    /// Panel `def` as the Customize window previews it: full size, its
    /// slideout open under it. Nothing in it runs.
    pub fn user_panel_preview<'a>(&'a self, def: &'a RibbonPanelDef) -> Element<'a, Message> {
        let look = Look {
            compact: false,
            preview: true,
        };
        let panel: Element<'a, Message> = if def.slideout_rows().is_empty() {
            self.user_body(def, look)
        } else {
            // Open, as on the ribbon: the tools, then the slideout over the
            // title strip, with the title in its footer. As wide as the
            // panel on the ribbon when it is there.
            let width = recent_bounds(&body_id(&def.alias))
                .map_or(Length::Shrink, |b| Length::Fixed(b.width + crate::ui::icons::hairline()));
            let tools = container(self.user_rows(&def.alias, def.main_rows(), look))
                .padding(Padding {
                    top: metrics::CONTENT_PAD_TOP,
                    right: metrics::CONTENT_PAD_SIDE,
                    bottom: metrics::CONTENT_PAD_BOTTOM,
                    left: metrics::CONTENT_PAD_SIDE,
                })
                .height(metrics::CONTENT_H)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(chrome::open_panel(theme))),
                    ..Default::default()
                });
            column![tools, self.user_slideout(def, look, width)]
                .width(width)
                .into()
        };
        container(panel)
            .style(|theme: &Theme| container::Style {
                background: Some(iced::Background::Color(chrome::panel(theme))),
                ..Default::default()
            })
            .into()
    }

    /// The open dropdown `id` of one of the user's panels: its slideout, a
    /// flyout's list, or the folded panel.
    pub(super) fn user_overlay<'a>(&'a self, id: &str, win: (f32, f32)) -> Option<Element<'a, Message>> {
        let look = Look {
            compact: false,
            preview: false,
        };
        if let Some(alias) = id.strip_prefix(SLIDE) {
            let def = self.user_panels.iter().find(|p| p.alias == alias)?;
            let body = recent_bounds(&body_id(alias))?;
            // Over the panel's title strip, one hairline wider than the
            // panel, as a shipped panel's slideout.
            let strip = if self.layout.show_panel_titles {
                metrics::SLIDE_OUT_TOP
            } else {
                metrics::SLIDE_OUT_TOP_THIN
            };
            let width = body.width + crate::ui::icons::hairline();
            let content = iced::widget::opaque(self.user_slideout(def, look, Length::Fixed(width)));
            let left = body.x.min(win.0 - width).max(0.0);
            let placed =
                position_ribbon_dropdown(content, false, left, body.y + body.height - strip);
            return Some(dropdown_backdrop(placed));
        }
        if let Some(alias) = id.strip_prefix(FOLD) {
            let def = self.user_panels.iter().find(|p| p.alias == alias)?;
            let anchor = recent_bounds(&fold_id(alias))?;
            let panel = container(column![
                self.user_body(def, look),
                if def.slideout_rows().is_empty() {
                    Element::from(Space::new().width(0).height(0))
                } else {
                    slide_box(self.user_rows(alias, def.slideout_rows(), look), Fill)
                }
            ])
            .style(|theme: &Theme| container::Style {
                background: Some(iced::Background::Color(chrome::panel(theme))),
                border: iced::Border {
                    color: chrome::page(theme),
                    width: crate::ui::icons::hairline(),
                    radius: 0.0.into(),
                },
                ..Default::default()
            });
            let placed = position_ribbon_dropdown(
                panel.into(),
                false,
                anchor.x.max(0.0),
                anchor.y + anchor.height,
            );
            return Some(dropdown_backdrop(placed));
        }
        let rest = id.strip_prefix(FLY)?;
        let (alias, flyout_id) = rest.split_once('/')?;
        let def = self.user_panels.iter().find(|p| p.alias == alias)?;
        let flyout = find_flyout(&def.rows, flyout_id)?;
        let anchor = recent_bounds(id)?;
        let rows = flyout.tools.iter().map(|tool| {
            let pick = Message::Ribbon(RibbonMsg::UserFlyoutPick {
                flyout: flyout.id.clone(),
                tool: tool.id.clone(),
                command: tool.command.clone(),
            });
            let content = row![
                make_icon(icon_of(tool, false), SMALL_ICON),
                text(tool_label(tool)).size(ui_text::UI)
            ]
            .spacing(6)
            .align_y(iced::Center);
            Element::from(
                button(content)
                    .on_press(pick)
                    .style(crate::ui::kit::dropdown_row_style)
                    .width(Fill)
                    .padding([4, 8]),
            )
        });
        let list = container(column(rows))
            .style(crate::ui::kit::menu::frame_style)
            .width(Length::Fixed(FLY_LIST_W));
        let left = anchor.x.min(win.0 - FLY_LIST_W).max(0.0);
        let placed = position_ribbon_dropdown(list.into(), false, left, anchor.y + anchor.height);
        Some(dropdown_backdrop(placed))
    }

    /// The flyout `flyout` was picked from: its face follows it.
    pub fn pick_user_flyout(&mut self, flyout: &str, tool: &str) {
        self.user_last.insert(flyout.to_string(), tool.to_string());
        self.open_dropdown = None;
    }
}

/// The flyout with id `id` in `rows`, looking into sub-panels too.
fn find_flyout<'d>(rows: &'d [PanelRow], id: &str) -> Option<&'d FlyoutDef> {
    rows.iter().flat_map(|r| r.items.iter()).find_map(|item| match item {
        PanelItem::Flyout(flyout) if flyout.id == id => Some(flyout),
        PanelItem::SubPanel(rows) => find_flyout(rows, id),
        _ => None,
    })
}

/// A slideout's rows, padded, on the open panel colour, `width` wide.
fn slide_box<'a>(content: Element<'a, Message>, width: Length) -> Element<'a, Message> {
    container(container(content).padding(metrics::CONTENT_PAD_SIDE))
        .width(width)
        .style(|theme: &Theme| container::Style {
            background: Some(iced::Background::Color(chrome::open_panel(theme))),
            border: iced::Border {
                color: chrome::page(theme),
                width: crate::ui::icons::hairline(),
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}

/// The corner arrow that runs `command`.
fn launcher<'a>(command: &str, height: f32, look: Look) -> Element<'a, Message> {
    let tool = Tool {
        command: command.to_string(),
        ..Tool::default()
    };
    let btn = button(
        container(
            iced::widget::svg(crate::ui::icons::themed_handle(crate::ui::icons::ARROW_LONG_RIGHT))
                .width(9)
                .height(9)
                .rotation(iced::Radians(std::f32::consts::FRAC_PI_4))
                .style(|theme: &Theme, _| iced::widget::svg::Style {
                    color: Some(chrome::title_text(theme)),
                }),
        )
        .center_x(Fill)
        .center_y(Fill),
    )
    .on_press_maybe(look.press(run(&tool)))
    .style(move |theme: &Theme, status| tool_btn_style(theme, false, status))
    .width(metrics::LAUNCHER_W)
    .height(height.min(metrics::LAUNCHER_H))
    .padding(0);
    with_tip(btn, command_verb(command).to_ascii_uppercase())
}

/// The command a control that is no ribbon list runs.
fn control_command(kind: ControlKind) -> &'static str {
    match kind {
        ControlKind::NamedView => "VIEW",
        ControlKind::Ucs => "UCSMAN",
        ControlKind::Workspace => "WSCURRENT",
        ControlKind::ViewportScale => "-VPORTS",
        ControlKind::UndoList => "UNDO",
        ControlKind::RedoList => "REDO",
        ControlKind::VisualStyle => "VISUALSTYLES",
        ControlKind::PlotStyle => "PLOTSTYLE",
        _ => "PROPERTIES",
    }
}

/// A panel of the user's made from a shipped panel: its parts as close as
/// the user's panels allow. Buttons keep their command, title and size;
/// dropdowns become flyouts; the combo groups become controls with their
/// buttons in a sub-panel. The panel's extra tools (`extras`) become its
/// slideout, a row per group, a tool with a submenu a flyout; its dialog
/// launcher comes along.
pub fn from_group(
    group: &crate::modules::RibbonGroup,
    alias: &str,
    extras: Option<&super::extras::PanelExtras>,
) -> RibbonPanelDef {
    use crate::modules::{ModuleEvent, RibbonItem, StyleKey, ToolDef};
    let tool = |def: &ToolDef| -> Tool {
        let command = match &def.event {
            ModuleEvent::Command(command) => command.clone(),
            _ => def.id.to_string(),
        };
        Tool {
            id: format!("{alias}.{}", def.id),
            title: crate::t!(def.label).replace('\n', " "),
            command,
            ..Tool::default()
        }
    };
    let button = |def: &ToolDef, style| PanelItem::Button {
        tool: tool(def),
        style,
    };
    let small_rows = |rows: &[Vec<ToolDef>]| -> Vec<PanelRow> {
        rows.iter()
            .map(|r| PanelRow {
                items: r
                    .iter()
                    .map(|def| button(def, ButtonStyle::SmallWithoutText))
                    .collect(),
            })
            .collect()
    };
    let flyout = |id: &str, label: &str, items: &[(&str, &str, IconKind)], style| {
        PanelItem::Flyout(FlyoutDef {
            id: format!("{alias}.{id}"),
            title: crate::t!(label).replace('\n', " "),
            tools: items
                .iter()
                .map(|(command, label, _)| Tool {
                    id: format!("{alias}.{command}"),
                    title: crate::t!(label).replace('\n', " "),
                    command: command.to_string(),
                    ..Tool::default()
                })
                .collect(),
            style,
            show_label: false,
            follow_last: true,
        })
    };
    let mut items = Vec::new();
    // Small items stack in threes, as the shipped panels draw them.
    let mut stack: Vec<PanelRow> = Vec::new();
    let flush = |stack: &mut Vec<PanelRow>, items: &mut Vec<PanelItem>| {
        if !stack.is_empty() {
            items.push(PanelItem::SubPanel(std::mem::take(stack)));
        }
    };
    for item in &group.tools {
        let small = match item {
            RibbonItem::Tool(def) => Some(button(def, ButtonStyle::SmallWithoutText)),
            RibbonItem::LabeledTool(def) => Some(button(def, ButtonStyle::SmallWithText)),
            RibbonItem::Dropdown { id, items, .. } => {
                Some(flyout(id, id, items, ButtonStyle::SmallWithoutText))
            }
            RibbonItem::LabeledDropdown {
                id, label, items, ..
            } => Some(flyout(id, label, items, ButtonStyle::SmallWithText)),
            _ => None,
        };
        if let Some(small) = small {
            stack.push(PanelRow { items: vec![small] });
            if stack.len() == 3 {
                flush(&mut stack, &mut items);
            }
            continue;
        }
        flush(&mut stack, &mut items);
        match item {
            RibbonItem::LargeTool(def) => items.push(button(def, ButtonStyle::LargeVertical)),
            RibbonItem::LargeDropdown {
                id, label, items: list, ..
            } => items.push(flyout(id, label, list, ButtonStyle::LargeVertical)),
            RibbonItem::ToolGrid { columns } => {
                // Columns of the grid become its rows' items, row by row.
                let height = columns.iter().map(Vec::len).max().unwrap_or(0);
                let rows = (0..height)
                    .map(|index| PanelRow {
                        items: columns
                            .iter()
                            .filter_map(|column| column.get(index))
                            .map(|def| button(def, ButtonStyle::SmallWithoutText))
                            .collect(),
                    })
                    .collect();
                items.push(PanelItem::SubPanel(rows));
            }
            RibbonItem::LayerComboGroup { row2, row3 } => {
                let mut rows = vec![PanelRow {
                    items: vec![PanelItem::Control(ControlKind::Layer)],
                }];
                rows.extend(small_rows(&[row2.clone(), row3.clone()]));
                items.push(PanelItem::SubPanel(rows));
            }
            RibbonItem::PropertiesGroup { match_prop } => {
                items.push(button(match_prop, ButtonStyle::LargeVertical));
                items.push(PanelItem::SubPanel(
                    [ControlKind::Color, ControlKind::Linetype, ControlKind::Lineweight]
                        .into_iter()
                        .map(|kind| PanelRow {
                            items: vec![PanelItem::Control(kind)],
                        })
                        .collect(),
                ));
            }
            RibbonItem::StyleComboGroup {
                style_key, rows, ..
            } => {
                let kind = match style_key {
                    StyleKey::TextStyle => ControlKind::TextStyle,
                    StyleKey::DimStyle => ControlKind::DimStyle,
                    StyleKey::MLeaderStyle => ControlKind::MleaderStyle,
                    StyleKey::TableStyle => ControlKind::TableStyle,
                };
                let mut sub = vec![PanelRow {
                    items: vec![PanelItem::Control(kind)],
                }];
                sub.extend(small_rows(rows));
                items.push(PanelItem::SubPanel(sub));
            }
            _ => {}
        }
    }
    flush(&mut stack, &mut items);
    let mut rows = vec![PanelRow { items }];
    let mut slideout_from = None;
    let mut launcher = None;
    if let Some(extras) = extras {
        launcher = extras.dialog.map(str::to_string);
        let slide: Vec<PanelRow> = extras
            .more
            .iter()
            .map(|more| PanelRow {
                items: more
                    .tools
                    .iter()
                    .map(|extra| {
                        if extra.options.is_empty() {
                            return button(&extra.tool, ButtonStyle::SmallWithoutText);
                        }
                        let mut tools = vec![tool(&extra.tool)];
                        tools.extend(extra.options.iter().map(|(command, label)| Tool {
                            id: format!("{alias}.{command}"),
                            title: crate::t!(label).replace('\n', " "),
                            command: command.to_string(),
                            ..Tool::default()
                        }));
                        PanelItem::Flyout(FlyoutDef {
                            id: format!("{alias}.{}.more", extra.tool.id),
                            title: crate::t!(extra.tool.label).replace('\n', " "),
                            tools,
                            style: ButtonStyle::SmallWithoutText,
                            show_label: false,
                            follow_last: true,
                        })
                    })
                    .collect(),
            })
            .filter(|row| !row.items.is_empty())
            .collect();
        if !slide.is_empty() {
            slideout_from = Some(rows.len());
            rows.extend(slide);
        }
    }
    RibbonPanelDef {
        alias: alias.to_string(),
        title: crate::t!(group.title).into_owned(),
        launcher,
        rows,
        slideout_from,
        ..RibbonPanelDef::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(rows: &[PanelRow]) -> usize {
        rows.iter()
            .flat_map(|r| r.items.iter())
            .map(|item| match item {
                PanelItem::SubPanel(rows) => count(rows),
                _ => 1,
            })
            .sum()
    }

    /// Every shipped panel can be duplicated: each of its items comes
    /// over as at least one part, and the copy's tools all have a command.
    #[test]
    fn every_shipped_panel_duplicates_into_a_panel_of_the_users() {
        let mut with_slideout = 0;
        for module in crate::modules::registry::all_modules() {
            for group in module.ribbon_groups() {
                let extras = super::super::extras::for_panel(&super::super::extras::panel_key(
                    module.id(),
                    group.title,
                ));
                let def = from_group(group, "copy", extras);
                let shipped_more = extras.map_or(0, |e| e.tools().count());
                if shipped_more > 0 {
                    with_slideout += 1;
                    let slid: usize = def.slideout_rows().iter().map(|r| r.items.len()).sum();
                    assert_eq!(slid, shipped_more, "{} › {}: its extra tools", module.id(), group.title);
                }
                assert!(
                    count(&def.rows) >= group.tools.len().min(1),
                    "{} › {}",
                    module.title(),
                    group.title
                );
                for tool in def.tools() {
                    assert!(!tool.command.trim().is_empty(), "{}", group.title);
                }
            }
        }
        assert!(with_slideout > 0, "Draw › Draw has extra tools");
    }

    #[test]
    fn a_macro_starts_its_command() {
        assert_eq!(command_verb("^C^C_LINE 0,0"), "LINE");
        assert_eq!(command_verb("  circle"), "circle");
        assert_eq!(command_verb(""), "");
    }

    #[test]
    fn compact_panels_draw_their_large_buttons_small() {
        let look = Look {
            compact: true,
            preview: false,
        };
        assert_eq!(look.style(ButtonStyle::LargeVertical), ButtonStyle::SmallWithText);
        assert_eq!(look.style(ButtonStyle::LargeWithoutText), ButtonStyle::SmallWithoutText);
        assert_eq!(look.style(ButtonStyle::SmallWithText), ButtonStyle::SmallWithText);
    }
}
