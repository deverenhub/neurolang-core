"""
Semantic Memory — Phase A Implementation

Knowledge graph storing concepts, facts, and relationships.
Uses NetworkX for graph operations with cosine-similarity lookup.

TODO(RESEARCH): Replace with GNN-backed knowledge graph
with learned embeddings and relational reasoning.
"""

import torch
import networkx as nx
from dataclasses import dataclass, field


@dataclass
class ConceptNode:
    """A concept in the semantic knowledge graph."""
    name: str
    embedding: torch.Tensor
    weight: float = 1.0
    metadata: dict = field(default_factory=dict)


class SemanticMemory:
    """Graph-structured long-term knowledge store."""

    def __init__(self) -> None:
        self._graph = nx.DiGraph()
        self._embeddings: dict[str, torch.Tensor] = {}

    @property
    def concept_count(self) -> int:
        return self._graph.number_of_nodes()

    @property
    def relation_count(self) -> int:
        return self._graph.number_of_edges()

    def add_concept(self, name: str, embedding: torch.Tensor, weight: float = 1.0) -> None:
        """Add or update a concept node."""
        self._graph.add_node(name, weight=weight)
        self._embeddings[name] = embedding.clone()

    def add_relation(self, source: str, target: str, relation: str = "related_to", weight: float = 1.0) -> bool:
        """Add a directed edge between two concepts."""
        if source not in self._graph or target not in self._graph:
            return False
        self._graph.add_edge(source, target, relation=relation, weight=weight)
        return True

    def get_concept(self, name: str) -> ConceptNode | None:
        """Retrieve a concept by name."""
        if name not in self._graph:
            return None
        emb = self._embeddings.get(name, torch.zeros(1))
        weight = self._graph.nodes[name].get("weight", 1.0)
        return ConceptNode(name=name, embedding=emb, weight=weight)

    def query(self, embedding: torch.Tensor, k: int = 5) -> list[ConceptNode]:
        """Find k most similar concepts by cosine similarity."""
        if not self._embeddings:
            return []

        query_flat = embedding.flatten().float()
        scored = []

        for name, emb in self._embeddings.items():
            emb_flat = emb.flatten().float()
            min_len = min(len(query_flat), len(emb_flat))
            if min_len == 0:
                continue

            dot = torch.dot(query_flat[:min_len], emb_flat[:min_len])
            norm = torch.norm(query_flat[:min_len]) * torch.norm(emb_flat[:min_len])
            sim = (dot / norm).item() if norm > 0 else 0.0
            scored.append((sim, name))

        scored.sort(reverse=True)
        results = []
        for _, name in scored[:k]:
            node = self.get_concept(name)
            if node:
                results.append(node)
        return results

    def get_neighbors(self, name: str) -> list[tuple[str, str]]:
        """Get all concepts connected to this one, with relation labels."""
        if name not in self._graph:
            return []
        neighbors = []
        for _, target, data in self._graph.edges(name, data=True):
            neighbors.append((target, data.get("relation", "related_to")))
        return neighbors

    def merge(self, name_a: str, name_b: str, merged_name: str | None = None) -> bool:
        """Merge two concepts into one, combining edges."""
        if name_a not in self._graph or name_b not in self._graph:
            return False

        new_name = merged_name or f"{name_a}+{name_b}"
        emb_a = self._embeddings[name_a]
        emb_b = self._embeddings[name_b]

        # Average embeddings
        min_len = min(len(emb_a.flatten()), len(emb_b.flatten()))
        new_emb = (emb_a.flatten()[:min_len] + emb_b.flatten()[:min_len]) / 2.0

        self.add_concept(new_name, new_emb)

        # Transfer edges
        for _, target, data in list(self._graph.edges(name_a, data=True)):
            if target != name_b:
                self._graph.add_edge(new_name, target, **data)
        for _, target, data in list(self._graph.edges(name_b, data=True)):
            if target != name_a:
                self._graph.add_edge(new_name, target, **data)

        self.prune(name_a)
        self.prune(name_b)
        return True

    def prune(self, name: str) -> bool:
        """Remove a concept and all its edges."""
        if name not in self._graph:
            return False
        self._graph.remove_node(name)
        self._embeddings.pop(name, None)
        return True

    def clear(self) -> None:
        """Clear entire knowledge graph."""
        self._graph.clear()
        self._embeddings.clear()
