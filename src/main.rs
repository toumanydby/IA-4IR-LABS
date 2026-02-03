#![allow(unused)] // suppress warnings for unused code (there is plenty when you start)

// declare other modules that are in other files and must be compiled
mod board;
mod heuristics;
mod min_heap;
mod search;

// import the content of the modules
use board::*;
use heuristics::*;
use search::*;

fn main() {
    // println!("I ain't doing nothing yet.")
    // let board = Board::new([[1, 2, 3], [4, 8, 5], [0, 7, 6]]);
    // let plan_to_goal = [
    //     Direction::Right,
    //     Direction::Up,
    //     Direction::Right,
    //     Direction::Down,
    // ];
    // board.is_valid_plan(&plan_to_goal);
    // board.play(&plan_to_goal);

    // TEST OF THE SEARCH ALGORITHM USING DIJKSTRA
    println!("TEST OF THE SEARCH ALGORITHM USING DIJKSTRA");
    for (expected_cost, init) in &INSTANCES[19..20] {
        let (path, stats) = search(*init);
        let path = path.expect("no plan for this board");
        let path :&[Direction] = &path;

        println!("{init}");
        println!("Here the statistics for the board above: \n\n\t-Expected cost: {expected_cost}\n\t-Runtime: {:?}\n\t-Nodes explored/expanded: {}",stats.runtime,stats.expanded);
        if(init.is_valid_plan(path)){
            init.play(path);
        }
    }

}
