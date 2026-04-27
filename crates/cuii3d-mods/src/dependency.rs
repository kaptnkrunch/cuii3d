//! Dependency Resolution — Topological sort for mod load order.

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone)]
pub struct DependencyResolver {
    nodes: HashMap<String, Vec<String>>,
}

impl DependencyResolver {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    pub fn add_mod(&mut self, id: String, depends: Vec<String>) {
        self.nodes.insert(id, depends);
    }

    pub fn resolve(&self) -> Result<Vec<String>, DependencyError> {
        // in_degree = number of prerequisites each node needs
        let mut in_degree: HashMap<String, usize> = HashMap::new();

        // Initialize all nodes with 0
        for node in self.nodes.keys() {
            in_degree.insert(node.clone(), 0);
        }

        // Count prerequisites: for each node's dependencies, increment the dependency's in_degree
        for (node, deps) in &self.nodes {
            for _dep in deps {
                let val = *in_degree.entry(node.clone()).or_insert(0);
                in_degree.insert(node.clone(), val + 1);
            }
        }

        let mut queue: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, &deg)| deg == 0)
            .map(|(k, _)| k.clone())
            .collect();

        let mut result = Vec::new();
        let mut visited: HashSet<String> = HashSet::new();

        while let Some(node) = queue.pop_front() {
            if visited.contains(&node) {
                continue;
            }
            visited.insert(node.clone());
            result.push(node.clone());

            for (next, deps) in &self.nodes {
                if deps.contains(&node) {
                    let deg = in_degree.get(next).copied().unwrap_or(0);
                    if deg > 0 {
                        in_degree.insert(next.clone(), deg - 1);
                        if deg - 1 == 0 {
                            queue.push_back(next.clone());
                        }
                    }
                }
            }
        }

        if result.len() != self.nodes.len() {
            let missing: Vec<String> = self
                .nodes
                .keys()
                .filter(|k| !visited.contains(*k))
                .cloned()
                .collect();
            return Err(DependencyError::Cycle { missing });
        }

        Ok(result)
    }
}

impl Default for DependencyResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum DependencyError {
    Cycle { missing: Vec<String> },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_chain() {
        let mut resolver = DependencyResolver::new();
        resolver.add_mod("a".into(), vec![]);
        resolver.add_mod("b".into(), vec!["a".into()]);
        resolver.add_mod("c".into(), vec!["b".into()]);

        let order = resolver.resolve().unwrap();
        assert_eq!(
            order,
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn test_diamond() {
        let mut resolver = DependencyResolver::new();
        resolver.add_mod("a".into(), vec![]);
        resolver.add_mod("b".into(), vec!["a".into()]);
        resolver.add_mod("c".into(), vec!["a".into()]);
        resolver.add_mod("d".into(), vec!["b".into(), "c".into()]);

        let order = resolver.resolve().unwrap();
        assert!(order.starts_with(&["a".to_string()]));
        assert!(order.ends_with(&["d".to_string()]));
    }
}
