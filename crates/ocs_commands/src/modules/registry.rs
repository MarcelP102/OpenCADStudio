// Core ribbon module registry — one boxed instance of every built-in CAD
// module, in ribbon-tab display order. External add-ons are appended on top
// of this list at runtime by `plugin::registry`.
//
// To add a core module:
//   1. Create src/modules/my_name/mod.rs  (implement CadModule as MyNameModule)
//   2. Add `pub mod my_name;` to src/modules/mod.rs
//   3. Add one `Box::new(super::my_name::MyNameModule)` line below, in the
//      position you want its tab to appear.
use crate::modules::CadModule;

/// Returns one boxed instance of every registered core CAD module.
/// Called once at startup by `Ribbon::new()`.
pub fn all_modules() -> Vec<Box<dyn CadModule>> {
    vec![
        Box::new(super::draw::DrawModule),
        Box::new(super::parametric::ParametricModule),
        Box::new(super::model::ModelModule),
        Box::new(super::surface::SurfaceModule),
        Box::new(super::mesh::MeshModule),
        Box::new(super::civil::CivilModule),
        Box::new(super::insert::InsertModule),
        Box::new(super::annotate::AnnotateModule),
        Box::new(super::view::ViewModule),
        Box::new(super::manage::ManageModule),
        Box::new(super::layout::LayoutModule),
        Box::new(super::block_editor::BlockEditorModule),
        Box::new(super::table_cell::TableCellModule),
        Box::new(super::text_editor::TextEditorModule),
    ]
}

/// Synonym command names, sub-command variants, and `-` command-line forms
/// mapped to the canonical command whose ribbon icon they share.
pub const COMMAND_ICON_ALIASES: &[(&str, &str)] = &[
    // Draw & shapes
    ("RECTANG", "RECT"),
    ("RECTANGLE", "RECT"),
    ("POLYGON", "POLY"),
    // Polygonal and Freehand have their own icons from the Revision Cloud
    // dropdown; Rectangular shares the face's.
    ("REVCLOUD_RECTANGULAR", "REVCLOUD"),
    ("CONSTRUCTIONLINE", "XLINE"),
    ("SPLINEFIT", "SPLINE"),
    ("FITSPLINE", "SPLINE"),
    ("SOLID", "SOLID2D"),
    ("SO", "SOLID2D"),
    ("DOUGHNUT", "DONUT"),
    ("BHATCH", "HATCH"),
    ("-HATCH", "HATCH"),
    ("-BHATCH", "HATCH"),
    ("BOUNDARY", "BPOLY"),
    ("-BOUNDARY", "BPOLY"),
    ("IMAGE", "IMAGEATTACH"),
    ("-IMAGE", "IMAGEATTACH"),
    // Modify & clipboard
    ("PASTE", "PASTECLIP"),
    ("ARRAY", "ARRAYRECT"),
    ("-ARRAY", "ARRAYRECT"),
    ("DRAWORDER", "DRAWORDER_FRONT"),
    ("3DMOVE", "MOVE"),
    ("3DROTATE", "ROTATE"),
    ("ROTATE3D", "ROTATE"),
    ("3DMIRROR", "MIRROR"),
    ("MIRROR3D", "MIRROR"),
    ("3DALIGN", "ALIGN"),
    ("ALIGN3D", "ALIGN"),
    ("3DSCALE", "SCALE"),
    ("SCALE3D", "SCALE"),
    ("-OVERKILL", "OVERKILL"),
    ("-SETBYLAYER", "SETBYLAYER"),
    ("-HATCHEDIT", "HATCHEDIT"),
    // 3D modeling & solids
    ("SOLIDFILLET", "FILLETEDGE"),
    ("SOLIDCHAMFER", "CHAMFEREDGE"),
    ("PYR", "PYRAMID"),
    ("SL", "SLICE"),
    ("FLATTEN", "FLATSHOT"),
    ("INF", "INTERFERE"),
    ("REG", "REGION"),
    // Layers & properties
    ("LAYER", "LAYERS"),
    ("-LAYER", "LAYERS"),
    ("LAYMCH", "LAYMATCH"),
    ("LAYDEL", "LAYERS"),
    ("LAYMRG", "LAYERS"),
    ("LAYTRANS", "LAYERS"),
    ("LAYERSTATE", "LAYERS"),
    ("LAS", "LAYERS"),
    ("LMAN", "LAYERS"),
    ("COLOUR", "COLOR"),
    ("DDCOLOR", "COLOR"),
    ("LINETYPE", "BYLAYER"),
    ("-LINETYPE", "BYLAYER"),
    ("DDLTYPE", "BYLAYER"),
    ("CHPROP", "PROPERTIES"),
    ("CHANGE", "PROPERTIES"),
    ("PROPS", "PROPERTIES"),
    ("PROPERTIESCLOSE", "PROPERTIES"),
    // Blocks, dynamic block authoring, references, underlays & point clouds
    ("-BLOCK", "BLOCK"),
    ("BMAKE", "BLOCK"),
    ("-BMAKE", "BLOCK"),
    ("-WBLOCK", "WBLOCK"),
    ("WB", "WBLOCK"),
    ("-WB", "WBLOCK"),
    ("-INSERT", "INSERT"),
    ("BLOCKPALETTE", "INSERT"),
    ("BLOCKSPALETTE", "INSERT"),
    ("BLOCKSPALETTECLOSE", "INSERT"),
    ("FILESPALETTECLOSE", "FILESPALETTE"),
    ("-ATTDEF", "ATTDEF"),
    ("-ATTEDIT", "ATTEDIT"),
    ("EATTEDIT", "ATTEDIT"),
    ("BATTMAN", "ATTMAN"),
    ("ATTREDEF", "ATTMAN"),
    ("ATTEXT", "DATAEXTRACTION"),
    ("EATTEXT", "DATAEXTRACTION"),
    ("-BEDIT", "BEDIT"),
    ("BPARAMETER", "PARAMETERS"),
    ("PARAMETERSCLOSE", "PARAMETERS"),
    ("BACTIONTOOL", "BACTION"),
    ("BARRAY", "BACTION"),
    ("BLOOKUPTABLE", "TABLE"),
    ("BTABLE", "TABLE"),
    ("BPROPERTIESTABLE", "TABLE"),
    ("BCLOSETESTBLOCK", "BCLOSE"),
    ("BAUTHORPALETTECLOSE", "BAUTHORPALETTE"),
    ("-REFEDIT", "REFEDIT"),
    ("-HYPERLINK", "HYPERLINK"),
    ("XCLIP", "CLIP"),
    ("PDFCLIP", "CLIP"),
    ("DWFCLIP", "CLIP"),
    ("DGNCLIP", "CLIP"),
    ("IMAGECLIP", "CLIP"),
    ("VPCLIP", "CLIP"),
    ("IMAGEADJUST", "ADJUST"),
    ("-IMAGEADJUST", "ADJUST"),
    ("PDFADJUST", "ADJUST"),
    ("DWFADJUST", "ADJUST"),
    ("DGNADJUST", "ADJUST"),
    ("-PDFIMPORT", "PDFIMPORT"),
    ("-PDFATTACH", "PDFATTACH"),
    ("DWFATTACH", "PDFATTACH"),
    ("-DWFATTACH", "PDFATTACH"),
    ("DGNATTACH", "PDFATTACH"),
    ("-DGNATTACH", "PDFATTACH"),
    ("UNDERLAY", "PDFATTACH"),
    ("-POINTCLOUDATTACH", "POINTCLOUDATTACH"),
    ("POINTCLOUDMANAGER", "POINTCLOUDATTACH"),
    ("-POINTCLOUDMANAGER", "POINTCLOUDATTACH"),
    ("POINTCLOUDMANAGERCLOSE", "POINTCLOUDATTACH"),
    ("XREF", "XATTACH"),
    ("-XREF", "XATTACH"),
    ("ATTACH", "XATTACH"),
    ("-ATTACH", "XATTACH"),
    ("EXTERNALREFERENCES", "XATTACH"),
    ("EXTERNALREFERENCESCLOSE", "XATTACH"),
    ("XOPEN", "OPEN"),
    ("IMAGEEMBED", "IMAGEATTACH"),
    ("ADCCLOSE", "ADCENTER"),
    // Annotation, dimensions, text, leaders & tables
    ("DTEXT", "TEXT"),
    ("-MTEXT", "MTEXT"),
    ("TEXTEDIT", "DDEDIT"),
    ("TEDIT", "DDEDIT"),
    ("MTEDIT", "DDEDIT"),
    ("TXT2MTXT", "MTEXT"),
    ("TCASE", "TEXT"),
    ("TCIRCLE", "CIRCLE"),
    ("TEXTFIT", "TEXT"),
    ("SCALETEXT", "TEXT"),
    ("JUSTIFYTEXT", "TEXT"),
    ("ARCTEXT", "TEXT"),
    ("TCOUNT", "TEXT"),
    ("SPELL", "TEXT"),
    ("FIELD", "TEXT"),
    ("UPDATEFIELD", "TEXT"),
    ("TEXTMASK", "WIPEOUT"),
    ("TEXTUNMASK", "WIPEOUT"),
    ("TEXTTOFRONT", "DRAWORDER_FRONT"),
    ("TEXTTOBACK", "DRAWORDER_BACK"),
    ("HATCHTOBACK", "DRAWORDER_BACK"),
    ("HB", "DRAWORDER_BACK"),
    ("-STYLE", "STYLE"),
    ("DDSTYLE", "STYLE"),
    ("STYLESMANAGER", "STYLE"),
    ("MLSTYLE", "MLEADERSTYLE"),
    ("-TABLE", "TABLE"),
    ("-TABLESTYLE", "TABLESTYLE"),
    ("QLEADER", "LEADER"),
    ("QL", "LEADER"),
    ("MLEADEREDIT", "MLEADERADD"),
    ("AIMLEADEREDITADD", "MLEADERADD"),
    ("AIMLEADEREDITREMOVE", "MLEADERREMOVE"),
    ("DIMHORIZONTAL", "DIMLINEAR"),
    ("DIMVERTICAL", "DIMLINEAR"),
    ("DIMROTATED", "DIMLINEAR"),
    ("DIMTED", "DIMTEDIT"),
    ("DSPACE", "DIMSPACE"),
    ("DIMJOG", "DIMJOGGED"),
    ("DJO", "DIMJOGGED"),
    ("JOGLINE", "DIMJOGLINE"),
    ("-DIMINSPECT", "DIMINSPECT"),
    ("DIMREASSOCIATE", "DIMEDIT"),
    ("DRE", "DIMEDIT"),
    ("DCE", "DIMCENTER"),
    ("CENTERMARK", "DIMCENTER"),
    ("CENTERRESET", "CENTERLINE"),
    ("CENTERREASSOCIATE", "CENTERLINE"),
    ("CENTERDISASSOCIATE", "CENTERLINE"),
    ("DDIM", "DIMSTYLE"),
    ("-DIMSTYLE", "DIMSTYLE"),
    ("COUNT", "COUNTLIST"),
    ("COUNTPALETTE", "COUNTLIST"),
    ("COUNTCLOSE", "COUNTLIST"),
    ("GEOMETRYCLEANUPCLOSE", "GEOMETRYCLEANUPOPEN"),
    ("NAMEDSELCLOSE", "NAMEDSELOPEN"),
    ("-SCALELISTEDIT", "SCALELISTEDIT"),
    ("ANNOUPDATE", "SCALELISTEDIT"),
    ("ANNORESET", "SCALELISTEDIT"),
    ("ANNOSCALE", "SCALELISTEDIT"),
    ("OBJECTSCALE", "SCALELISTEDIT"),
    ("-OBJECTSCALE", "SCALELISTEDIT"),
    ("AIOBJECTSCALEADD", "SCALELISTEDIT"),
    ("AIOBJECTSCALEREMOVE", "SCALELISTEDIT"),
    ("-DATAEXTRACTION", "DATAEXTRACTION"),
    ("DE", "DATAEXTRACTION"),
    // Inquiry, selection & clipboard
    ("LI", "LIST"),
    ("DBLIST", "LIST"),
    ("STATUS", "LIST"),
    ("MASSPROP", "AREA"),
    ("CAL", "QUICKCALC"),
    ("SELECT", "SELECTALL"),
    ("PSELECT", "SELECTALL"),
    ("DESELECT", "SELECTALL"),
    ("DESELALL", "SELECTALL"),
    ("SELECTSIMILAR", "SELECTALL"),
    ("SELSIM", "SELECTALL"),
    ("ADDSELECTED", "SELECTALL"),
    ("FI", "FILTER"),
    ("COPYBASE", "COPYCLIP"),
    ("CUTBASE", "CUTCLIP"),
    ("NCOPYALL", "NCOPY"),
    ("OOPS", "UNDO"),
    ("CLR", "CLEAR"),
    // Parametric constraints
    ("GCCOINCIDENT", "CCONSTRAINT"),
    ("GCHORIZONTAL", "HCONSTRAINT"),
    ("GCVERTICAL", "VCONSTRAINT"),
    ("GCPERPENDICULAR", "QCONSTRAINT"),
    ("GCPARALLEL", "PCONSTRAINT"),
    ("GCTANGENT", "TCONSTRAINT"),
    ("GCSMOOTH", "SCONSTRAINT"),
    ("GCCONCENTRIC", "CNCONSTRAINT"),
    ("GCCOLLINEAR", "LCONSTRAINT"),
    ("GCSYMMETRIC", "SYCONSTRAINT"),
    ("GCEQUAL", "ECONSTRAINT"),
    ("GCFIX", "FXCONSTRAINT"),
    ("DIMCONSTRAINT", "DCONSTRAINT"),
    ("DCALIGNED", "DCONSTRAINT"),
    ("DCHORIZONTAL", "DCONSTRAINT"),
    ("DCVERTICAL", "DCONSTRAINT"),
    ("DCLINEAR", "DCONSTRAINT"),
    ("DCRADIUS", "DCONSTRAINT"),
    ("DCDIAMETER", "DCONSTRAINT"),
    ("DCANGULAR", "ACONSTRAINT"),
    ("-PARAMETERS", "PARAMETERS"),
    ("-PAR", "PARAMETERS"),
    // View, layout, manage, import/export & file
    ("-VIEW", "VIEW"),
    ("PLAN", "VIEW_TOP"),
    ("-VPORTS", "VPORTS"),
    ("VPJOIN", "VPORTS"),
    ("SYNCPVIEWPORTS", "VPORTS"),
    ("VPSYNC", "VPORTS"),
    ("HORIZONTAL", "TILEHORIZ"),
    ("VERTICAL", "TILEVERT"),
    ("-PAN", "PAN"),
    ("ORBIT", "3DORBIT"),
    ("3DO", "3DORBIT"),
    ("3O", "3DORBIT"),
    ("ZS", "ZOOM"),
    ("HI", "HIDE"),
    ("VS", "VISUALSTYLES"),
    ("PERSP", "PERSPECTIVE"),
    ("-MVIEW", "MVIEW"),
    ("MSPACE", "MVIEW"),
    ("MS", "MVIEW"),
    ("PSPACE", "MVIEW"),
    ("PS", "MVIEW"),
    ("CHSPACE", "MVIEW"),
    ("ALIGNSPACE", "MVIEW"),
    ("MVSETUP", "MVIEW"),
    ("LAYOUTMANAGER", "LAYOUT"),
    ("LAYOUTPANEL", "LAYOUT"),
    ("CLEANSCREEN", "CLEANSCREENON"),
    ("DSETTINGS", "OSNAP"),
    ("ISODRAFT", "SNAP"),
    ("ISOPLANE", "SNAP"),
    ("PLOT", "PRINT"),
    ("-PLOT", "PRINT"),
    ("QUICKPRINT", "PRINT"),
    ("PRINTALL", "PRINT"),
    ("PUBLISH", "PRINT"),
    ("MULTIPLOT", "PRINT"),
    ("PRINTERS", "PRINT"),
    ("PLOTSTYLE", "PAGESETUP"),
    ("PLOTSTYLEEDITOR", "PAGESETUP"),
    ("PLOTSTYLEPANEL", "PAGESETUP"),
    ("PSETUPIN", "PAGESETUP"),
    ("-PURGE", "PURGE"),
    ("-PU", "PURGE"),
    ("PREFERENCES", "OPTIONS"),
    ("UNITS", "OPTIONS"),
    ("UN", "OPTIONS"),
    ("DDUNITS", "OPTIONS"),
    ("DWGUNITS", "OPTIONS"),
    ("CUI", "USERINTERFACE"),
    ("CUILOAD", "CUIIMPORT"),
    ("SHORTCUTS", "ALIASEDIT"),
    ("RIBBON", "USERINTERFACE"),
    ("RIBBONCLOSE", "USERINTERFACE"),
    ("TOOLPALETTESCLOSE", "TOOLPALETTES"),
    ("SHEETSETHIDE", "SHEETSET"),
    ("NEWSHEETSET", "SHEETSET"),
    ("OPENSHEETSET", "SHEETSET"),
    ("SAVEALL", "SAVE"),
    ("QS", "QSAVE"),
    ("SA", "SAVEAS"),
    ("EXPORTSTEP", "EXPORT"),
    ("STEPOUT", "EXPORT"),
    ("STPOUT", "EXPORT"),
    ("EXPORTSTL", "EXPORT"),
    ("STLOUT", "EXPORT"),
    ("FBXEXPORT", "EXPORT"),
    ("EXPORTSVG", "EXPORT"),
    ("EXPORTDWF", "EXPORT"),
    ("PNGOUT", "EXPORT"),
    ("JPGOUT", "EXPORT"),
    ("BMPOUT", "EXPORT"),
    ("TIFOUT", "EXPORT"),
    ("ETRANSMIT", "EXPORT"),
    ("ARCHIVE", "EXPORT"),
    ("IMPORT", "IMPORTOBJ"),
    ("OBJIMPORT", "IMPORTOBJ"),
    ("ACISIN", "IMPORTOBJ"),
    ("WMFIN", "IMPORTOBJ"),
    ("SVGIN", "IMPORTOBJ"),
    ("REDRAWALL", "REDRAW"),
    ("REGEN", "REDRAW"),
    ("REGENALL", "REDRAW"),
    ("XRELOAD", "REDRAW"),
    ("DWGPROP", "DWGPROPS"),
    ("MREDO", "REDO"),
    ("AI_SELALL", "SELECTALL"),
];

/// Dedicated `VAR` badge SVG for system variables and `SETVAR`.
pub static SYSVAR_ICON: &[u8] = include_bytes!("../../../../assets/icons/sysvar.svg");

/// Names of system variables, which the application registers here (its
/// SETVAR tables, and each module that answers a variable of its own) so
/// HELP and the `VAR` badge know them without a second list.
pub struct VariableNames(pub fn() -> Vec<&'static str>);
inventory::collect!(VariableNames);

/// Every system variable the registry knows: the header variables and the
/// ones the application registers (`VariableNames`): its SETVAR tables and
/// the modules that answer a variable of their own.
pub fn system_variables() -> impl Iterator<Item = &'static str> {
    crate::entities::header_vars::HEADER_VARS
        .iter()
        .map(|var| var.name)
        .chain(inventory::iter::<VariableNames>.into_iter().flat_map(|source| (source.0)()))
}

/// Whether `name` is a registered system variable (HELP opens its own page).
pub fn is_system_variable(name: &str) -> bool {
    system_variables().any(|sysvar| sysvar.eq_ignore_ascii_case(name))
}

/// Applicable-command side table for the quad cursor menu
/// (docs/quad-menu.md §3.3): canonical `entity_type_name()` keys
/// (src/entities/traits.rs:174) mapped to 6–12 existing OCS commands, generic
/// modify first, then the type-specific edits. Labels and icons resolve
/// through the command table (`ocs_ui::ui::command_table`).
pub static QUAD_ENTITY_COMMANDS: &[(&str, &[&str])] = &[
    (
        "Line",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "ARRAYRECT",
            "FILLET",
            "CHAMFER",
            "TRIM",
            "EXTEND",
            "LENGTHEN",
            "BREAK",
            "ERASE",
        ],
    ),
    (
        "CenterMark",
        &["MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "ERASE"],
    ),
    (
        "CenterLine",
        &["MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "ERASE"],
    ),
    (
        "LwPolyline",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "PEDIT", "OFFSET", "EXPLODE", "ERASE",
        ],
    ),
    (
        "Revcloud",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "REVCLOUD_RECTANGULAR",
            "REVCLOUD_POLYGONAL",
            "ERASE",
        ],
    ),
    (
        "Circle",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "OFFSET", "ERASE",
        ],
    ),
    (
        "Arc",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "OFFSET",
            "LENGTHEN",
            "DIMRADIUS",
            "ERASE",
        ],
    ),
    (
        "Ellipse",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "ARRAYRECT",
            "OFFSET",
            "ERASE",
        ],
    ),
    (
        "Spline",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "SPLINEDIT",
            "LENGTHEN",
            "ERASE",
        ],
    ),
    (
        "Point",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MATCHPROP",
            "LIST",
            "ERASE",
        ],
    ),
    (
        "MText",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "ARRAYRECT",
            "TEXTEDIT",
            "MTEDIT",
            "TXT2MTXT",
            "ERASE",
        ],
    ),
    (
        "Text",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "TEXTEDIT", "TXT2MTXT", "ERASE",
        ],
    ),
    (
        "Dimension",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "DIMEDIT",
            "DIMTEDIT",
            "DIMSPACE",
            "DIMOVERRIDE",
            "DIMBREAK",
            "DIMCENTER",
            "ERASE",
        ],
    ),
    (
        "Hatch",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "OFFSET",
            "HATCHEDIT",
            "MATCHPROP",
            "ERASE",
        ],
    ),
    (
        "Insert",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "ARRAYRECT",
            "EXPLODE",
            "CLIP",
            "BEDIT",
            "REFEDIT",
            "RESETBLOCK",
            "ERASE",
        ],
    ),
    (
        "MultiLeader",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "EXPLODE", "ERASE",
        ],
    ),
    (
        "Leader",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "MIRROR", "LEADER", "EXPLODE", "ERASE",
        ],
    ),
    (
        "Table",
        &[
            "MOVE", "COPY", "ROTATE", "SCALE", "TABLEDIT", "EXPLODE", "ERASE",
        ],
    ),
    (
        "Viewport",
        &["MOVE", "COPY", "SCALE", "VPLAYER", "VPCLIP", "ERASE"],
    ),
    (
        "Solid",
        &[
            "MOVE",
            "COPY",
            "ROTATE",
            "SCALE",
            "MIRROR",
            "ARRAYRECT",
            "EXPLODE",
            "ERASE",
        ],
    ),
];

/// The applicable commands of one entity type key: exact canonical
/// (`entity_type_name()`) match first, then a case-insensitive fallback, so
/// plugins using their own `class_id` casing still resolve. Unknown keys give
/// an empty slice.
pub fn quad_entity_commands(type_key: &str) -> &'static [&'static str] {
    if let Some((_, cmds)) = QUAD_ENTITY_COMMANDS
        .iter()
        .find(|(key, _)| *key == type_key)
    {
        return cmds;
    }
    QUAD_ENTITY_COMMANDS
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(type_key))
        .map_or(&[], |(_, cmds)| cmds)
}

/// Creation commands the No Selection quad offers as tabs, grouped under
/// short labels (docs/quad-menu.md §1, "No Selection Quad" row). Every
/// command resolves a ribbon icon exactly like the ribbon itself.
pub static QUAD_NO_SELECTION_COMMAND_GROUPS: &[(&str, &[&str])] = &[
    (
        "Draw",
        &[
            "LINE", "CIRCLE", "ARC", "ELLIPSE", "RECT", "PLINE", "SPLINE", "POINT", "HATCH",
            "REVCLOUD",
        ],
    ),
    (
        "Dimension",
        &[
            "DIMLINEAR",
            "DIMALIGNED",
            "DIMRADIUS",
            "DIMDIAMETER",
            "DIMANGULAR",
            "DIMJOGGED",
            "DIMCENTER",
        ],
    ),
    (
        "Annotate",
        &["TEXT", "MTEXT", "LEADER", "MLEADER", "TABLE", "ATTDEF"],
    ),
    ("Block", &["INSERT", "BEDIT", "ATTEDIT", "XATTACH"]),
];

/// The No Selection quad's tab groups (label + creation commands).
pub fn quad_no_selection_groups() -> &'static [(&'static str, &'static [&'static str])] {
    QUAD_NO_SELECTION_COMMAND_GROUPS
}

#[cfg(test)]
mod quad_registry_tests {
    use super::*;

    #[test]
    fn quad_entity_tables_stay_unique() {
        let mut all: Vec<&str> = Vec::new();
        for (type_key, cmds) in QUAD_ENTITY_COMMANDS.iter() {
            assert!(!cmds.is_empty(), "no commands for {type_key}");
            for cmd in *cmds {
                assert_eq!(
                    *cmd,
                    cmd.to_ascii_uppercase(),
                    "quad commands must be upper-case command lines: {cmd}"
                );
                assert_eq!(
                    cmds.iter().filter(|c| **c == *cmd).count(),
                    1,
                    "duplicate command {cmd} in the {type_key} quad table"
                );
            }
            all.extend_from_slice(cmds);
        }
        assert!(all.contains(&"MOVE"), "generic modify must lead the tables");
    }

    #[test]
    fn quad_entity_commands_lookup() {
        let line = quad_entity_commands("Line");
        assert!(!line.is_empty());
        assert_eq!(quad_entity_commands("line"), line);
        assert_eq!(quad_entity_commands("LINE"), line);
        assert_eq!(
            quad_entity_commands("lwPOLYLINE"),
            quad_entity_commands("LwPolyline")
        );
        assert_eq!(quad_entity_commands("Hatch"), quad_entity_commands("HATCH"));
        assert!(quad_entity_commands("NotAnEntity").is_empty());
        assert!(quad_entity_commands("").is_empty());
    }
}
