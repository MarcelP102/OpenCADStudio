// Annotate module — dimension, text, leader, table, and markup tools.

pub mod aligned_dim;
pub mod angular_dim;
pub mod annotation_scale;
pub mod arc_length_dim;
pub mod count_cmd;
pub mod data_extract;
pub mod extraction_catalog;
pub mod data_link;
pub mod ddedit;
pub mod diameter_dim;
pub mod dim_baseline;
pub mod dim_cmd;
pub mod dim_continue;
pub mod dim_distribute;
pub mod dim_inspect;
pub mod dimbreak;
pub mod dimedit;
pub mod dimjogline;
pub mod dimoverride;
pub mod dimreassociate;
pub mod dimspace;
pub mod dimtedit;
pub mod field_cmd;
pub mod jogged_radius_dim;
pub mod leader_cmd;
pub mod linear_dim;
pub mod mleader_cmd;
pub mod mleader_edit;
pub mod mtext;
pub mod ordinate_dim;
pub mod point_table_cmd;
pub mod qdim;
pub mod radius_dim;
pub mod table_cmd;
pub mod text;
pub mod text_edit;
pub mod textedit;
pub mod tolerance_cmd;
pub mod txt2mtxt;


/// A text height the way the Text panel shows it (no trailing zeros).
pub fn text_height_label(height: f64) -> String {
    let text = format!("{height:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

