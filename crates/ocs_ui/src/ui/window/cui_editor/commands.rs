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

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn f3_steps_round_the_matches() {
        assert_eq!(step(0, 3, true), 1);
        assert_eq!(step(2, 3, true), 0);
        assert_eq!(step(0, 3, false), 2);
        assert_eq!(step(5, 0, true), 0);
    }
}
