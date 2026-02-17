# NeuroLang Development Environment
# Includes Rust compiler, Python runtime, and all dependencies.
#
# Build:  docker build -t neurolang-dev .
# Run:    docker run -it --rm -v $(pwd):/workspace neurolang-dev
# Test:   docker run --rm neurolang-dev cargo test && pytest

FROM rust:1.75-bookworm AS rust-base

# System dependencies
RUN apt-get update && apt-get install -y \
    python3.11 \
    python3.11-venv \
    python3-pip \
    git \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Python virtual environment
RUN python3.11 -m venv /opt/venv
ENV PATH="/opt/venv/bin:$PATH"

# Python dependencies
COPY pyproject.toml /tmp/pyproject.toml
RUN pip install --upgrade pip setuptools wheel \
    && cd /tmp && pip install -e ".[dev]" || pip install \
    torch \
    numpy \
    scipy \
    faiss-cpu \
    networkx \
    pyyaml \
    rich \
    pytest \
    pytest-cov \
    hypothesis \
    ruff \
    mypy

# Rust dependencies (pre-fetch for caching)
WORKDIR /tmp/neurolang-cache
COPY Cargo.toml /tmp/neurolang-cache/Cargo.toml
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release 2>/dev/null || true \
    && rm -rf src

# Working directory
WORKDIR /workspace

# Default: interactive shell
CMD ["/bin/bash"]

# --- Research variant ---
# docker build --target research -t neurolang-research .
FROM rust-base AS research

RUN pip install \
    jupyter \
    jupyterlab \
    matplotlib \
    seaborn \
    pandas \
    plotly

EXPOSE 8888
CMD ["jupyter", "lab", "--ip=0.0.0.0", "--allow-root", "--no-browser"]
