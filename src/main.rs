use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, Write};

struct Graph {
    labels: Vec<String>,
    neighbors: Vec<Vec<usize>>,
    edges: usize,
}

impl Graph {
    fn read(nodes: impl BufRead, edges: impl BufRead, dot: bool) -> io::Result<Self> {
        let mut ids = HashMap::new();
        let mut labels = Vec::new();
        if dot {
            println!("graph {{");
        }
        for line in nodes.lines() {
            let line = line?;
            let mut fields = line.split_whitespace();
            if let (Some(id), Some(label), None) = (fields.next(), fields.next(), fields.next()) {
                let index = labels.len();
                ids.insert(id.to_owned(), index);
                labels.push(label.to_owned());
                if dot {
                    println!("    {index} [label={label:?}];");
                }
            } else {
                eprintln!("Invalid node line format: {line}");
            }
        }

        let mut neighbors = vec![Vec::new(); labels.len()];
        let mut count = 0;
        for line in edges.lines() {
            let line = line?;
            let mut fields = line.split_whitespace();
            let (Some(a), Some(b), Some(label), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                eprintln!("Invalid edge line format: {line}");
                continue;
            };
            let (Some(&u), Some(&v)) = (ids.get(a), ids.get(b)) else {
                eprintln!("Node index not found for edge: {a} - {b}");
                continue;
            };
            neighbors[u].push(v);
            neighbors[v].push(u);
            count += 1;
            if dot {
                println!("    {u} -- {v} [label={label:?}];");
            }
        }
        if dot {
            println!("}}");
        }
        Ok(Self {
            labels,
            neighbors,
            edges: count,
        })
    }

    // Every edge costs one step. First discovery gives a shortest path.
    fn shortest_path(&self, start: usize, end: usize) -> Option<Vec<&str>> {
        let mut parent = vec![None; self.labels.len()];
        parent[start] = Some(start);
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            if node == end {
                let mut path = vec![self.labels[end].as_str()];
                let mut current = end;
                while current != start {
                    current = parent[current]?;
                    path.push(&self.labels[current]);
                }
                path.reverse();
                return Some(path);
            }
            for &next in &self.neighbors[node] {
                if parent[next].is_none() {
                    parent[next] = Some(node);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

fn main() -> io::Result<()> {
    let dot = std::env::args().any(|arg| arg == "--dot");
    let graph = Graph::read(
        io::BufReader::new(File::open("nodes.txt")?),
        io::BufReader::new(File::open("edges.txt")?),
        dot,
    )?;
    if dot {
        return Ok(());
    }
    println!("Number of nodes: {}", graph.labels.len());
    println!("Number of edges: {}", graph.edges);

    let mut start = String::new();
    let mut end = String::new();
    print!("Enter start label: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut start)?;
    print!("Enter end label: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut end)?;
    let (start, end) = (start.trim(), end.trim());
    let index = |name: &str| graph.labels.iter().rposition(|label| label == name);
    if let (Some(from), Some(to)) = (index(start), index(end)) {
        if let Some(path) = graph.shortest_path(from, to) {
            println!("Shortest path from {start} to {end}: {}", path.join(" -> "));
        } else {
            eprintln!("No valid path found from {start} to {end}.");
        }
    } else {
        eprintln!("Invalid start or end label.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_graph_has_one_undirected_edge() {
        let g = Graph::read(
            &include_bytes!("../nodes.txt")[..],
            &include_bytes!("../edges.txt")[..],
            false,
        )
        .unwrap();
        assert_eq!(g.edges, 1);
        assert_eq!(g.neighbors, [vec![1], vec![0]]);
        assert_eq!(g.shortest_path(0, 1).unwrap(), ["ELA", "Math"]);
        assert_eq!(g.shortest_path(1, 0).unwrap(), ["Math", "ELA"]);
    }

    #[test]
    fn paths_follow_predecessors_even_when_distances_are_not_node_indices() {
        let nodes = b"9 Island\n3 End\n14 Start\n6 Via\n1 A\n8 B\n";
        let edges = b"14 1 a\n1 8 b\n8 3 c\n14 6 d\n6 3 e\n6 6 loop\n14 6 parallel\n";
        let g = Graph::read(&nodes[..], &edges[..], false).unwrap();
        assert_eq!(g.shortest_path(2, 1).unwrap(), ["Start", "Via", "End"]);
        assert_eq!(g.shortest_path(2, 2).unwrap(), ["Start"]);
        assert_eq!(g.shortest_path(2, 0), None);
    }
}
