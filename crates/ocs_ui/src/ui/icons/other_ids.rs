//! The picture IDs other CAD programs' customization files use for their
//! built-in icons, and the OCS icon that shows for each, so a file brought
//! over from one shows OCS's icons on its buttons. Only names: no pictures
//! are taken. An ID that is already an OCS icon's name (`gc_horizontal`,
//! `dim_linear` as a file name) needs no line here.
//!
//! Sorted by ID (the lookup searches it); a new icon whose ID differs from
//! its OCS name adds a line.

pub(super) static OTHER_IDS: &[(&str, &str)] = &[
    ("3darray", "model/array3d"),
    ("acis_body_imprint", "model/imprint"),
    ("acis_box", "model/box"),
    ("acis_cone", "model/cone"),
    ("acis_cylinder", "model/cylinder"),
    ("acis_extrude", "model/extrude"),
    ("acis_face_extrude", "model/color_edges"),
    ("acis_intersect", "model/intersect"),
    ("acis_pyramid", "model/pyramid"),
    ("acis_revolve", "model/revolve"),
    ("acis_slice", "model/slice"),
    ("acis_sphere", "model/sphere"),
    ("acis_subtract", "model/subtract"),
    ("acis_torus", "model/torus"),
    ("acis_union", "model/union"),
    ("acis_wedge", "model/wedge"),
    ("aimleaderedit_add", "mleader_add"),
    ("aimleaderedit_remove", "mleader_remove"),
    ("arraypath", "array_path"),
    ("arraypolar", "array_polar"),
    ("arrayrect", "array_rect"),
    ("bactionset", "blocks/select_objects"),
    ("base", "base_point"),
    ("bconstruction", "ui/eye"),
    ("bedit_save", "mt_ok"),
    ("bminsert", "blocks/insert"),
    ("break", "modify_break"),
    ("bsaveas", "ui/save"),
    ("circle_r", "circle/circle_cr"),
    ("copyclip", "copy_clip"),
    ("cutclip", "cut"),
    ("db_alignment", "constrain/parameters"),
    ("dimaligned", "dim_aligned"),
    ("dimangular", "dim_angular"),
    ("dimarc", "dim_arc"),
    ("dimbaseline", "dim_baseline"),
    ("dimbreak", "dim_break"),
    ("dimcontinue", "dim_continue"),
    ("dimdiameter", "dim_diameter"),
    ("dimedit_oblique", "dim_edit"),
    ("dimlinear", "dim_linear"),
    ("dimordinate", "dim_ordinate"),
    ("dimoverride", "dim_style"),
    ("dimradius", "dim_radius"),
    ("dimreassociate", "sync"),
    ("dimspace", "dim_space"),
    ("dimtedit", "dim_tedit"),
    ("ellipse_", "ellipse/ellipse_axis"),
    ("et_copytolayer", "layers/copytolayer"),
    ("et_laymch", "layers/laymatch"),
    ("gradient", "hatch/hatch_gradient"),
    ("hatch", "hatch/hatch_lines"),
    ("hatchedit", "modify_hatchedit"),
    ("id", "ui/pick_point"),
    ("join", "modify_join"),
    ("lengthen", "modify_lengthen"),
    ("matchprop", "match_prop"),
    ("mleaderalign", "mleader_align"),
    ("mleadercollect", "mleader_collect"),
    ("mview", "viewport"),
    ("osnap_m2p", "osnap/mtp"),
    ("pasteblock", "paste_block"),
    ("pasteclip", "paste"),
    ("pasteorig", "paste_orig"),
    ("pastespec", "paste_special"),
    ("pb_autoconstrain", "constrain/auto"),
    ("pedit", "modify_pedit"),
    ("pline", "polyline"),
    ("polygon", "shapes/poly_i"),
    ("rectang", "shapes/rect"),
    ("reverse", "modify_reverse"),
    ("url", "ui/arrow_long_right"),
    ("vports_layer", "layers/layvpfrz"),
    ("xedges", "model/extract_edges"),
    ("xref_clip", "xclip"),
];

#[cfg(test)]
mod tests {
    use super::super::{builtin_icon, ICON_LEAVES, ICON_NAMES};
    use super::OTHER_IDS;

    /// The table is sorted and has each ID once, so the lookup finds them;
    /// every icon it names exists, and no ID is an icon's own name (that
    /// line would never be read).
    #[test]
    fn every_other_id_names_an_icon_that_exists() {
        assert!(
            OTHER_IDS.windows(2).all(|w| w[0].0 < w[1].0),
            "sorted, once each"
        );
        for (id, icon) in OTHER_IDS {
            assert!(
                ICON_NAMES.iter().any(|(name, _)| name == icon),
                "{id} -> {icon}"
            );
            assert!(
                !ICON_NAMES.iter().any(|(name, _)| name == id),
                "{id} is an icon"
            );
            assert!(
                !ICON_LEAVES.iter().any(|(leaf, _)| leaf == id),
                "{id} is a file name"
            );
        }
    }

    /// An icon is found by its path, by its file name when no other icon
    /// has it, even under another folder, and by another program's ID; a
    /// file name two icons share needs its folder.
    #[test]
    fn an_icon_is_found_by_path_file_name_and_other_id() {
        let horizontal = builtin_icon("constrain/gc_horizontal").expect("by path");
        assert_eq!(builtin_icon("gc_horizontal"), Some(horizontal));
        assert_eq!(builtin_icon("draw/gc_horizontal"), Some(horizontal));
        assert_eq!(builtin_icon("dimangular"), builtin_icon("dim_angular"));
        assert!(builtin_icon("dimangular").is_some());
        assert!(builtin_icon("model/box").is_some());
        assert!(builtin_icon("box").is_none(), "mesh/box and model/box");
        assert!(builtin_icon("no_such_icon").is_none());
    }
}
