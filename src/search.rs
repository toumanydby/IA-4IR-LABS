use crate::board::*;
use crate::heuristics::*;
use crate::min_heap::*;
use std::collections::*;
use std::path;
use std::time::Duration;

/// Statistics of the search, used to evaluate the performance of the search algorithms.
/// Feel free to add more fields to this struct if you need them.
pub struct Stats {
    /// Numbers of states expanded during search
    pub expanded: usize,
    /// Total runtime spend in the search.
    ///
    /// ```rust
    /// let start_time: Instant = std::time::Instant::now();
    /// // do something
    /// let runtime: Duration = start_time.elapsed();
    /// ```
    pub runtime: Duration,
}

impl Stats {
    /// Creates a new `Stats` instance with the given expanded states count and runtime.
    pub fn new(expanded: usize, runtime: Duration) -> Stats {
        Stats { expanded, runtime }
    }
}

pub fn search(init_state: Board) -> (Option<Vec<Direction>>, Stats) {
    // record the start time when starting the search (so we can later the time that elapsed since)
    let start = std::time::Instant::now();

    // frontier: MinHeap provide allows to store the states to explore, with associated priority
    let mut heap: MinHeap<Board> = MinHeap::new();
    heap.insert(init_state, 0);
    // the standard library provides a HashMap, that can be used to store the cost and predecessors of each state
    // assocaciates each state on the frontier to the best cost to reach it
    let mut path_costs: HashMap<Board, u32> = HashMap::new();
    path_costs.insert(init_state, 0);
    // assocaciates each state on the frontier to the its best parent state and the action to it (parent, action)
    let mut predecessors: HashMap<Board, (Board, Direction)> = HashMap::new();

    // keeps track all states that have been expanded
    let mut expanded: HashSet<Board> = HashSet::new();

    while !heap.is_empty() {
        let state = heap.pop().unwrap();

        if expanded.contains(&state) {
            continue;
        }
        if (Board::GOAL == state) {
            let mut plan: Vec<Direction> = Vec::new();
            let mut current_state = state;
            // om reconstruit les parents grace aux predecesseurs
            while current_state != init_state {
                let (parent, action) = predecessors[&current_state];
                plan.push(action);
                current_state = parent;
            }
            plan.reverse();
            let runtime = start.elapsed();
            let stats = Stats::new(expanded.len(), runtime);
            return (Some(plan), stats);
        }
        for action in DIRECTIONS {
            let current_state = match state.apply(action){
                Some(board) => board,
                None => continue,
            };
            let cost: &u32 = &(path_costs[&state] + 1);
            if (!path_costs.contains_key(&current_state) 
                || cost < path_costs.get(&current_state).unwrap()
            ){
                path_costs.insert(current_state, *cost);
                predecessors.insert(current_state,(state,action));
                heap.insert(current_state,*cost);
            }
        expanded.insert(state);
        }
    }

    // here is an example to measure the runtime and returns the statistics
    let runtime = start.elapsed();
    // example to construct a Stats instance
    let stats = Stats::new(0, runtime);
    // return the results and associated stats
    (None, stats)
}

#[cfg(test)]
mod test {

    #[test]
    fn test_search() {
        use super::*;

        // validates that search does return the optimal plan on the first 20 isntances

        for (expected_cost, init) in &INSTANCES[0..20] {
            /// use the statistics explore the evolution of the runtime and 
            /// the number of nodes explored with the distance to the goal

            let (path, stats) = search(*init);
            let path = path.expect("no plan");
            
            println!("Here the statistics for the board above: \n\t-Expected cost: {expected_cost}\n\t-Runtime: {:?}\n\t-Nodes explored/expanded: {}",stats.runtime,stats.expanded);
            println!("{init}");
            assert!(init.is_valid_plan(&path));
            assert_eq!(path.len(), *expected_cost as usize);
        }
    }
}
