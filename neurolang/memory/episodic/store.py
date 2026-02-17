"""
Episodic Memory — Phase A Implementation

Stores timestamped experiences, searchable by cosine similarity.

TODO(RESEARCH): Replace with FAISS-backed vector store and
learned embeddings for experience encoding.
"""

import time

import torch

from neurolang.consciousness.interfaces.core import Episode


class EpisodicMemory:
    """Long-term store of experiences with similarity search."""

    def __init__(self) -> None:
        self._episodes: list[Episode] = []

    @property
    def count(self) -> int:
        return len(self._episodes)

    def store(self, data: torch.Tensor, tag: str | None = None) -> Episode:
        """Store a new experience."""
        episode = Episode(
            data=data.clone(),
            timestamp=time.time(),
            tag=tag,
            embedding=data.clone().flatten(),
        )
        self._episodes.append(episode)
        return episode

    def recall(self, query: torch.Tensor, k: int = 3) -> list[Episode]:
        """Recall k most similar episodes by cosine similarity."""
        if not self._episodes:
            return []

        query_flat = query.flatten().float()
        scored = []

        for ep in self._episodes:
            emb = ep.embedding if ep.embedding is not None else ep.data.flatten()
            emb = emb.float()

            # Cosine similarity
            norm_q = torch.norm(query_flat)
            norm_e = torch.norm(emb)
            if norm_q > 0 and norm_e > 0:
                # Pad/truncate to match sizes
                min_len = min(len(query_flat), len(emb))
                sim = torch.dot(query_flat[:min_len], emb[:min_len]) / (norm_q * norm_e)
                scored.append((sim.item(), ep))
            else:
                scored.append((0.0, ep))

            ep.access_count += 1

        scored.sort(key=lambda x: x[0], reverse=True)
        return [ep for _, ep in scored[:k]]

    def recent(self, hours: float = 24) -> list[Episode]:
        """Get episodes from the last N hours."""
        cutoff = time.time() - (hours * 3600)
        return [ep for ep in self._episodes if ep.timestamp >= cutoff]

    def forget(self, episode: Episode) -> bool:
        """Remove an episode from memory."""
        try:
            self._episodes.remove(episode)
            return True
        except ValueError:
            return False

    def clear(self) -> None:
        """Clear all episodes."""
        self._episodes.clear()
