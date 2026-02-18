# ============================================================================
# NeuroLang Development Environment
# Usage:
#   docker build -t neurolang-dev .
#   docker run -it -v $(pwd):/workspace neurolang-dev
# ============================================================================

FROM rust:1.78-bookworm AS base

# System dependencies
RUN apt-get update && apt-get install -y \
    python3.11 \
    python3.11-venv \
    python3-pip \
    git \
    curl \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

# Rust tools
RUN rustup component add clippy rustfmt
RUN cargo install cargo-watch cargo-tarpaulin

# Python setup
RUN python3 -m pip install --break-system-packages --upgrade pip

WORKDIR /workspace

# Copy dependency files first (cache layer)
COPY Cargo.toml Cargo.lock* ./
COPY pyproject.toml ./

# Pre-fetch Rust dependencies
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs \
    && cargo fetch \
    && rm -rf src

# Install Python dependencies
RUN pip install --break-system-packages \
    torch \
    numpy \
    networkx \
    pytest \
    ruff

# Copy full source
COPY . .

# Build
RUN cargo build

# Default: interactive shell
CMD ["/bin/bash"]

# ============================================================================
# Research variant — adds Jupyter for scientists
# Usage: docker build --target research -t neurolang-research .
# ============================================================================
FROM base AS research

RUN pip install --break-system-packages \
    jupyter \
    matplotlib \
    scipy \
    scikit-learn

EXPOSE 8888
CMD ["jupyter", "notebook", "--ip=0.0.0.0", "--allow-root", "--no-browser"]
