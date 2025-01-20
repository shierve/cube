// IDA* implementation
use std::collections::HashMap;
use std::hash::Hash;

pub struct Search<'a, T>
where T: Clone + PartialEq + Hash + Eq,
{
    start: T,
    goal: T, // TODO: needed? goal will be when heuristic is 0
    heuristic: Box<dyn Fn(&T) -> u32 + 'a>, // Returns a lower bound for number of steps to reach the goal state
    next_states: Box<dyn Fn(&T, Option<u32>) -> Vec<Option<T>> + 'a>, // Returns a list of possible next states

    memo_prune: HashMap<T, u32>,
}

impl<'a, T: Clone + PartialEq + Hash + Eq> Search<'a, T> {
    pub fn new(start: T, goal: T, heuristic: Box<dyn Fn(&T) -> u32 + 'a>, next_states: Box<dyn Fn(&T, Option<u32>) -> Vec<Option<T>> + 'a>) -> Self {
        Search {
            start: start.clone(),
            goal: goal,
            heuristic,
            next_states,
            memo_prune: HashMap::new(),
        }
    }

    fn lower_bound(&self, state: &T) -> u32 {
        if self.memo_prune.contains_key(state) {
            return *self.memo_prune.get(state).unwrap();
        }
        return (self.heuristic)(state);
    }

    // Finds a single shortest solution
    pub fn search(&mut self, max_bound: u32, last_move: Option<u32>) -> Option<Vec<u32>> {
        let mut bound = (self.heuristic)(&self.start);
        loop {
            let f = self.search_internal(&self.start.clone(), 0, bound, last_move);
            if f.is_some() {
                return f;
            }
            bound += 1;
            if bound > max_bound {
                return None;
            }
        }
    }

    // Recursive search
    fn search_internal(&mut self, state: &T, g: u32, bound: u32, last_move: Option<u32>) -> Option<Vec<u32>> {
        if *state == self.goal {
            // if (g == bound) {
            return Some(Vec::new());
            // } else { return None; }
        }
        let f = g + self.lower_bound(state);
        if f > bound {
            return None;
        }
        // for all next states recursively call search_internal
        for (i, next) in (self.next_states)(state, last_move).iter().enumerate() {
            if next.is_none() { continue; }
            let r = self.search_internal(&(next.clone().unwrap()), g + 1, bound, Some(i as u32)); // Move cost fixed to 1
            if r.is_some() {
                let mut v = Vec::new();
                v.push(i as u32);
                v.extend(r.unwrap());
                return Some(v);
            }
        }
        self.memo_prune.insert(state.clone(), (bound-g)+1);
        return None;
    }

    // Finds all solutions of exactly length bound
    pub fn search_all(&mut self, bound: u32) -> Vec<Vec<u32>> {
        return self.search_all_internal(&self.start.clone(), 0, bound, Vec::new());
    }

    // Recursive search (returns all solutions of length bound)
    fn search_all_internal(&mut self, state: &T, g: u32, bound: u32, path: Vec<u32>) -> Vec<Vec<u32>> {
        if *state == self.goal {
            if g == bound {
                return vec![path];
            } else {
                return Vec::new();
            }
        }
        let f = g + self.lower_bound(state);
        if f > bound {
            return Vec::new();
        }
        let mut solutions = Vec::new();
        // for all next states recursively call search_internal
        let last_move = if path.len() > 0 { Some(*path.last().unwrap()) } else { None };
        for (i, next) in (self.next_states)(state, last_move).iter().enumerate() {
            if next.is_none() { continue; }
            let mut path2 = path.clone();
            path2.push(i as u32);
            let r = self.search_all_internal(&(next.clone().unwrap()), g + 1, bound, path2); // Move cost fixed to 1
            for s in r {
                solutions.push(s);
            }
        }
        if solutions.len() == 0 {
            self.memo_prune.insert(state.clone(), (bound-g)+1);
        }
        return solutions;
    }
}

// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search() {
        let start = 0;
        let goal = 10;
        let heuristic = move |&x: &i32| -> u32 { (goal - x).abs() as u32 };
        let next_states = |&x: &i32, _| -> Vec<Option<i32>> {
            return vec![Some(x + 1), Some(x), Some(x - 1)];
        };
        let mut search = Search::new(start, goal, Box::new(heuristic), Box::new(next_states));
        let solution = search.search(100, None);
        assert_eq!(solution, Some(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    }

    #[test]
    fn test_search_all() {
        let start = 0;
        let goal = 10;
        let heuristic = move |&x: &i32| -> u32 { (goal - x).abs() as u32 };
        let next_states = |&x: &i32, _| -> Vec<Option<i32>> {
            return vec![Some(x + 1), Some(x), Some(x - 1)];
        };
        let mut search = Search::new(start, goal, Box::new(heuristic), Box::new(next_states));
        let mut solutions = search.search_all(10);
        assert_eq!(solutions.len(), 1);
        assert_eq!(solutions[0], vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        solutions = search.search_all(11);
        assert_eq!(solutions.len(), 10);
        assert_eq!(solutions[0], vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
    }
}
