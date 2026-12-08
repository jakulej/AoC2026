use std::collections::{HashMap, HashSet};

pub fn resolve(input: &[u8]) -> String {
    let mut graph = input_graph(input);
    while graph.len() > 1 {
        let nodes_to_del:Vec<usize> = graph.iter().filter(|(_,v)| v.len()<=3).map(|(k,_)| k).cloned().collect();
        nodes_to_del.iter().for_each(|n| delete_node(*n, &mut graph));
    }
    graph
    .keys()
    .next()
    .unwrap()
    .to_string()
}
fn input_graph(input: &[u8]) -> HashMap<usize, HashSet<usize>> {
    let mut nodes: HashMap<usize, HashSet<usize>> = HashMap::new();

    input.split(|b| b == &b'\n').for_each(|line| {
        let (node, neib) = line.split_at(line.iter().position(|b| b == &b'-').unwrap());
        let (_, neib) = neib.split_first().unwrap();
        let node = std::str::from_utf8(node).unwrap().parse::<usize>().unwrap();
        let neib: HashSet<usize> = neib
            .split(|b| b == &b',')
            .map(|n| std::str::from_utf8(n).unwrap().parse::<usize>().unwrap())
            .collect();

        nodes
            .entry(node)
            .and_modify(|n| n.extend(neib.clone()))
            .or_insert(HashSet::from(neib.clone()));
        neib.iter().for_each(|current_neib| {
            nodes
                .entry(*current_neib)
                .and_modify(|n| {n.insert(node);})
                .or_insert(HashSet::from([node]));
        });
    });
    nodes
}
fn delete_node(node: usize, graph: &mut HashMap<usize, HashSet<usize>>) {
    let neib = graph.get(&node).unwrap().clone();

    neib.iter().for_each(|node_to_del| {
        if let Some(set) = graph.get_mut(node_to_del) {
            set.remove(&node);
        }
    });

    graph.remove(&node);
}
