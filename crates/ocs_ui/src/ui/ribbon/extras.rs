//! The slide-outs and dialog launchers of the ribbon's own panels, read
//! from the shipped customization file (`main.cui`): each panel's slideout
//! rows and launcher, made into the host's [`PanelExtras`] by
//! [`super::native::to_native`]. The kinds themselves (slide-out layouts,
//! tools, launcher anchors) are the host's, in `ocs_commands`.

use std::sync::OnceLock;

pub use crate::modules::panel_extras::*;

fn keep(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn keep_list(list: Vec<(&'static str, &'static str)>) -> &'static [(&'static str, &'static str)] {
    Box::leak(list.into_boxed_slice())
}

/// Every shipped panel's extras, made once.
fn shipped() -> &'static [PanelExtras] {
    static SHIPPED: OnceLock<Vec<PanelExtras>> = OnceLock::new();
    SHIPPED.get_or_init(|| {
        let main = crate::ui::cui::main_cui();
        let mut out = Vec::new();
        for tab in &main.ribbon_tabs {
            let Some(module) = super::user_tabs::shipped_module(&tab.alias) else {
                continue;
            };
            for alias in &tab.panels {
                let native = main
                    .ribbon_panel(alias)
                    .and_then(|panel| super::native::to_native(panel, &module, &keep, &keep_list));
                out.extend(native.and_then(|native| native.extras));
            }
        }
        out
    })
}

/// The extras of the panel `key` (`module/title`), if it has any.
pub fn for_panel(key: &str) -> Option<&'static PanelExtras> {
    shipped().iter().find(|extras| extras.key == key)
}

/// Every panel's extras.
pub fn all() -> impl Iterator<Item = &'static PanelExtras> {
    shipped().iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_knows_its_key_and_title() {
        let draw = for_panel("draw/Draw").expect("Draw › Draw");
        assert_eq!(draw.key, "draw/Draw");
        assert_eq!(draw.title(), "Draw");
        assert_eq!(draw.id, DRAW_ID);
        assert_eq!(
            for_panel("insert/Block Definition")
                .expect("Insert › Block Definition")
                .title(),
            "Block Definition"
        );
        assert!(for_panel("insert/Reference").is_some_and(|r| r.dialog.is_some()));
    }

    #[test]
    fn home_block_has_a_slide_out_and_insert_block_does_not() {
        assert!(for_panel("draw/Block").is_some());
        assert!(for_panel("insert/Block").is_none());
    }

    #[test]
    fn slide_out_ids_are_unique() {
        let ids: Vec<_> = all().map(|e| e.id).collect();
        assert!(ids.len() > 10, "{ids:?}");
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[..i].contains(id), "{id} is used twice");
        }
    }

    #[test]
    fn split_tools_follow_plain_tools() {
        for extras in all() {
            let tools: Vec<_> = extras.tools().collect();
            let first_split = tools
                .iter()
                .position(|tool| !tool.options.is_empty())
                .unwrap_or(tools.len());
            assert!(tools[first_split..]
                .iter()
                .all(|tool| !tool.options.is_empty()));
        }
    }

    /// The slide-outs with a look of their own keep it.
    #[test]
    fn special_slide_outs_keep_their_look() {
        let layout = |key: &str| for_panel(key).map(|extras| extras.layout);
        assert_eq!(layout("insert/Reference"), Some(Layout::Reference));
        assert_eq!(layout("annotate/Centerlines"), Some(Layout::CenterLayer));
    }
}
