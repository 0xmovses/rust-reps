// 5.1 — Number of Islands — reference solution
//
// Flow: scan every cell; whenever you find land ('1') that hasn't been
// visited yet, that's a NEW island — increment the counter and flood-fill
// (DFS here) outward in the 4 cardinal directions, marking every
// connected land cell as visited so it's never counted again. Using a
// HashSet<(usize, usize)> for `visited` keeps the input grid untouched;
// mutating the grid in place (writing '0' over visited land) would save
// that memory at the cost of destroying the input — worth calling out
// the tradeoff explicitly in an interview.

use std::collections::HashSet;

pub fn num_islands(grid: &Vec<Vec<char>>) -> i32 {
    if grid.is_empty() {
        return 0;
    }
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut count = 0;

    fn dfs(
        grid: &Vec<Vec<char>>,
        visited: &mut HashSet<(usize, usize)>,
        r: usize,
        c: usize,
        rows: usize,
        cols: usize,
    ) {
        if visited.contains(&(r, c)) || grid[r][c] != '1' {
            return;
        }
        visited.insert((r, c));

        if r > 0 {
            dfs(grid, visited, r - 1, c, rows, cols);
        }
        if r + 1 < rows {
            dfs(grid, visited, r + 1, c, rows, cols);
        }
        if c > 0 {
            dfs(grid, visited, r, c - 1, rows, cols);
        }
        if c + 1 < cols {
            dfs(grid, visited, r, c + 1, rows, cols);
        }
    }

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '1' && !visited.contains(&(r, c)) {
                count += 1;
                dfs(grid, &mut visited, r, c, rows, cols);
            }
        }
    }

    count
}

// Variation: max area of island. Same scan/flood-fill shape, but the
// flood-fill returns the size of the island it just filled instead of
// nothing, and we track a running max instead of a count.
pub fn max_area_of_island(grid: &Vec<Vec<char>>) -> i32 {
    if grid.is_empty() {
        return 0;
    }
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut best = 0;

    fn dfs(
        grid: &Vec<Vec<char>>,
        visited: &mut HashSet<(usize, usize)>,
        r: usize,
        c: usize,
        rows: usize,
        cols: usize,
    ) -> i32 {
        if visited.contains(&(r, c)) || grid[r][c] != '1' {
            return 0;
        }
        visited.insert((r, c));

        let mut area = 1;
        if r > 0 {
            area += dfs(grid, visited, r - 1, c, rows, cols);
        }
        if r + 1 < rows {
            area += dfs(grid, visited, r + 1, c, rows, cols);
        }
        if c > 0 {
            area += dfs(grid, visited, r, c - 1, rows, cols);
        }
        if c + 1 < cols {
            area += dfs(grid, visited, r, c + 1, rows, cols);
        }
        area
    }

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '1' && !visited.contains(&(r, c)) {
                best = best.max(dfs(grid, &mut visited, r, c, rows, cols));
            }
        }
    }

    best
}
