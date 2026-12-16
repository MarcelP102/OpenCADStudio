//! The command search: the commands it finds join the available tools
//! (see [`super::tools`]); F3 and Shift+F3 step through the matches.

/// Most commands the search lists.
pub const MAX_ROWS: usize = 200;

/// The step through `count` matches from `hit`: forward, or back.
pub fn step(hit: usize, count: usize, forward: bool) -> usize {
    if count == 0 {
        0
    } else if forward {
        (hit + 1) % count
    } else {
        (hit + count - 1) % count
    }
}
