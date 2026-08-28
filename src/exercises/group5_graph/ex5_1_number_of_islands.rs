//! 5.1 — Number of Islands
//!
//! Given a 2D grid of '1' (land) and '0' (water), count the number of
//! islands (connected via up/down/left/right).
//!
//! Practice: DFS or BFS with a visited: HashSet<(usize, usize)> or
//! in-place grid mutation — decide out loud which you'd choose and why
//! (mutating input vs. extra memory).

pub fn num_islands(grid: &Vec<Vec<char>>) -> i32 {
    // TODO: for each unvisited '1' cell, run a DFS/BFS flood-fill marking
    // connected land as visited (either via a HashSet<(usize, usize)>, or
    // by mutating a clone of the grid), incrementing a counter once per
    // new island found.
    todo!()
}

// --- Variation (Max Area of Island) --------------------------------------
// Same connectivity rules, but return the area (cell count) of the
// largest island instead of the island count. Return 0 if there is no
// land.

pub fn max_area_of_island(grid: &Vec<Vec<char>>) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn example_basic() {
        let g = grid(&[
            "11110",
            "11010",
            "11000",
            "00000",
        ]);
        assert_eq!(num_islands(&g), 1);
    }

    #[test]
    fn multiple_islands() {
        let g = grid(&[
            "11000",
            "11000",
            "00100",
            "00011",
        ]);
        assert_eq!(num_islands(&g), 3);
    }

    #[test]
    fn no_land() {
        let g = grid(&["000", "000"]);
        assert_eq!(num_islands(&g), 0);
    }

    #[test]
    fn all_land() {
        let g = grid(&["111", "111"]);
        assert_eq!(num_islands(&g), 1);
    }

    #[test]
    fn diagonal_land_not_connected() {
        // diagonally adjacent land is NOT connected — only 4-directional
        let g = grid(&["10", "01"]);
        assert_eq!(num_islands(&g), 2);
    }

    #[test]
    fn single_cell_grid() {
        assert_eq!(num_islands(&grid(&["1"])), 1);
        assert_eq!(num_islands(&grid(&["0"])), 0);
    }

    #[test]
    fn variant_max_area_basic() {
        let g = grid(&[
            "11000",
            "11000",
            "00100",
            "00011",
        ]);
        assert_eq!(max_area_of_island(&g), 4);
    }

    #[test]
    fn variant_max_area_no_land() {
        let g = grid(&["000", "000"]);
        assert_eq!(max_area_of_island(&g), 0);
    }

    #[test]
    fn variant_max_area_single_cell_islands() {
        let g = grid(&["101", "000", "101"]);
        assert_eq!(max_area_of_island(&g), 1);
    }
}
