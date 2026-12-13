use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;

use super::intent::Stage;

/// A directed-acyclic graph of pipeline stages.
pub struct WorkflowDag {
    pub graph: DiGraph<Stage, ()>,
    pub indices: HashMap<String, NodeIndex>,
}

impl WorkflowDag {
    /// Build a linear DAG from an ordered stage list.
    ///
    /// Each stage depends on the one before it.
    pub fn from_stages(stages: &[Stage]) -> Self {
        let mut graph = DiGraph::new();
        let mut indices: HashMap<String, NodeIndex> = HashMap::new();

        let mut prev: Option<NodeIndex> = None;
        for stage in stages {
            let idx = graph.add_node(stage.clone());
            indices.insert(stage.name().to_owned(), idx);
            if let Some(p) = prev {
                graph.add_edge(p, idx, ());
            }
            prev = Some(idx);
        }

        Self { graph, indices }
    }

    /// Returns the topologically ordered list of stages.
    ///
    /// Panics if the graph has cycles (not possible with `from_stages`).
    pub fn topological_order(&self) -> Vec<&Stage> {
        petgraph::algo::toposort(&self.graph, None)
            .expect("workflow DAG must be acyclic")
            .into_iter()
            .map(|idx| &self.graph[idx])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orchestrator::intent::Stage;

    #[test]
    fn linear_dag_preserves_order() {
        let stages = vec![Stage::Download, Stage::Transcribe, Stage::Analyze];
        let dag = WorkflowDag::from_stages(&stages);
        let order = dag.topological_order();
        assert_eq!(order[0], &Stage::Download);
        assert_eq!(order[1], &Stage::Transcribe);
        assert_eq!(order[2], &Stage::Analyze);
    }

    #[test]
    fn empty_stages_produces_empty_dag() {
        let dag = WorkflowDag::from_stages(&[]);
        assert_eq!(dag.topological_order().len(), 0);
    }

    #[test]
    fn single_stage_dag() {
        let dag = WorkflowDag::from_stages(&[Stage::Download]);
        let order = dag.topological_order();
        assert_eq!(order.len(), 1);
        assert_eq!(order[0], &Stage::Download);
    }
}
