use crate::solvers::PuzzleProcessor;
use std::str::FromStr;

pub struct Solver {}

impl Solver {
    pub fn parse_edges(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<(usize, usize)> {
        let mut edges = vec![];
        for line in lines {
            let (s_id, links) = line
                .split_once('-')
                .expect("input line must have dash separator");
            let s_id = usize::from_str(s_id).expect("must parse source id as integer");
            for t_id in links.split(',') {
                let t_id = usize::from_str(t_id).expect("must parse target id as integer");
                edges.push((s_id, t_id));
            }
        }
        return edges;
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        //         let edges = self.parse_edges(lines);
        //         let graph: DirectedCsrGraph<usize> = GraphBuilder::new()
        //             .edges(edges.clone().into_iter().chain(edges.into_iter().rev()))
        //             .build();
        //
        //         let (ranks, _, _) = page_rank(&graph, PageRankConfig::new(10, 1E-4, 0.85));
        //
        //         let (idx, x) = ranks
        //             .iter()
        //             .enumerate()
        //             .max_by(|(_, a), (_, b)| a.total_cmp(b))
        //             .expect("there should be a max pagerank node");
        //         println!("{:?} {:?} {:?}", idx, x, ranks);
        //         println!(
        //             "{:?} {:?} {:?}",
        //             graph.node_count(),
        //             graph.edge_count(),
        //             graph.in_degree(1),
        //         );
        //         return idx as u128;
        return vec![];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        return vec![];
    }
}
