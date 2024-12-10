use std::collections::{HashMap, HashSet};

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut parsing_rules = true;
    // target page ---pointsto---> required pages
    let mut requirements = Graph::<usize>::new();
    // first ---pointsto---> next
    let mut orders = Graph::<usize>::new();
    let mut already_ordered_middles = 0;
    let mut reordered_middels = 0;
    let input = std::fs::read_to_string(input_filepath)?;
    input.split('\n').for_each(|line| {
        if line == "" {
            parsing_rules = false;
            return;
        }
        if parsing_rules {
            let [first, then] = line
                .split('|')
                .map(|s| {
                    s.parse::<usize>()
                        .expect(&format!("can't parse rule: {:#?}", s))
                })
                .collect::<Vec<_>>()[..]
            else {
                panic!("more than 2 nums??");
            };
            requirements.insert_edge(then, first);
            orders.insert_edge(first, then);
        } else {
            let pages: Vec<usize> = line
                .split(',')
                .map(|s| {
                    s.parse::<usize>()
                        .expect(&format!("can't parse pages: {:#?}", s))
                })
                .collect();
            let pages_set = HashSet::from_iter(pages.clone());
            let is_order_wrong = pages.iter().enumerate().any(|(idx, &p)| {
                requirements
                    // required pages
                    .get_neighbours(p)
                    // relevant only
                    .intersection(&pages_set)
                    .collect::<HashSet<_>>()
                    // already printed
                    .difference(&HashSet::from_iter(&pages[..idx]))
                    .collect::<HashSet<_>>()
                    // not satisfied
                    .len()
                    > 0
            });
            if !is_order_wrong {
                already_ordered_middles += pages[pages.len() / 2];
            } else {
                let these_pages = orders.subgraph(&pages_set);
                let good_order = these_pages.topo_sort();
                reordered_middels += good_order[good_order.len() / 2];
            }
        }
    });
    println!("{}", already_ordered_middles);
    println!("{}", reordered_middels);
    Ok(())
}

struct Graph<TVertex: Eq + std::hash::Hash + Copy> {
    vertices: HashSet<TVertex>,
    edges: HashMap<TVertex, HashSet<TVertex>>,
}

impl<TVertex: Eq + std::hash::Hash + Copy> Graph<TVertex> {
    fn new() -> Self {
        Self {
            vertices: HashSet::new(),
            edges: HashMap::new(),
        }
    }

    fn insert_edge(&mut self, from: TVertex, to: TVertex) -> bool {
        self.vertices.insert(from);
        self.vertices.insert(to);
        self.edges
            .entry(from)
            .or_insert_with(HashSet::new)
            .insert(to)
    }

    fn get_neighbours(&self, v: TVertex) -> &HashSet<TVertex> {
        &self.edges[&v]
    }

    fn subgraph(&self, vs: &HashSet<TVertex>) -> Self {
        let mut result = Self {
            vertices: vs.clone(),
            edges: HashMap::new(),
        };
        vs.iter().for_each(|v| match self.edges.get(v) {
            Some(neighbours) => {
                result.edges.insert(
                    *v,
                    neighbours.intersection(vs).copied().collect::<HashSet<_>>(),
                );
            }
            None => (),
        });
        result
    }

    fn topo_sort(&self) -> Vec<TVertex> {
        let mut result = vec![];
        let mut visited = HashSet::new();
        self.vertices.iter().for_each(|v| {
            self.topo_dfs(v, &mut visited, &mut |v| {
                result.push(v.clone());
            });
        });
        result.reverse();
        result
    }

    fn topo_dfs(
        &self,
        v: &TVertex,
        visited: &mut HashSet<TVertex>,
        visit_fn: &mut impl FnMut(&TVertex) -> (),
    ) -> bool {
        if visited.contains(v) {
            return false;
        }
        visited.insert(v.clone());
        match self.edges.get(v) {
            None => (),
            Some(neighbours) => neighbours.iter().for_each(|v| {
                self.topo_dfs(v, visited, visit_fn);
            }),
        }
        visit_fn(v);
        true
    }
}
