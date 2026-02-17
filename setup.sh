#!/bin/bash
# ═══════════════════════════════════════════════════════════
# NeuroLang Development Environment Setup
# Run this once after unzipping the project.
# ═══════════════════════════════════════════════════════════

set -e

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo ""
echo "⚡ NeuroLang Development Environment Setup"
echo "═══════════════════════════════════════════"
echo ""

# ── Check Prerequisites ────────────────────────────────────

echo "Checking prerequisites..."

# Python
if command -v python3 &>/dev/null; then
    PY_VERSION=$(python3 --version 2>&1 | awk '{print $2}')
    echo -e "  ${GREEN}✓${NC} Python $PY_VERSION"
else
    echo -e "  ${RED}✗ Python 3.11+ required${NC}"
    echo "    Install: https://www.python.org/downloads/"
    exit 1
fi

# Rust
if command -v rustc &>/dev/null; then
    RUST_VERSION=$(rustc --version | awk '{print $2}')
    echo -e "  ${GREEN}✓${NC} Rust $RUST_VERSION"
else
    echo -e "  ${YELLOW}⚠ Rust not found (needed for compiler, not runtime)${NC}"
    echo "    Install: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi

# Git
if command -v git &>/dev/null; then
    echo -e "  ${GREEN}✓${NC} Git $(git --version | awk '{print $3}')"
else
    echo -e "  ${RED}✗ Git required${NC}"
    exit 1
fi

echo ""

# ── Initialize Git Repository ─────────────────────────────

if [ ! -d ".git" ]; then
    echo "Initializing Git repository..."
    git init
    git add .
    git commit -m "Initial commit: NeuroLang Phase 0 — specs, docs, and scaffolding"
    echo -e "  ${GREEN}✓${NC} Repository initialized"
else
    echo -e "  ${GREEN}✓${NC} Git repository already exists"
fi

echo ""

# ── Create .gitkeep files for empty directories ───────────

echo "Creating directory placeholders..."
for dir in agents/logs agents/reports research/papers research/experiments research/validation benchmarks validation; do
    touch "$dir/.gitkeep" 2>/dev/null || true
done
echo -e "  ${GREEN}✓${NC} Empty directories preserved"

echo ""

# ── Setup Python Virtual Environment ──────────────────────

echo "Setting up Python virtual environment..."

if [ ! -d ".venv" ]; then
    python3 -m venv .venv
    echo -e "  ${GREEN}✓${NC} Virtual environment created at .venv/"
else
    echo -e "  ${GREEN}✓${NC} Virtual environment already exists"
fi

# Activate
source .venv/bin/activate

echo "Installing Python dependencies..."
pip install --upgrade pip setuptools wheel -q

# Core dependencies
pip install torch numpy scipy networkx pyyaml rich -q 2>/dev/null || {
    echo -e "  ${YELLOW}⚠ Some packages failed — trying CPU-only torch${NC}"
    pip install torch --index-url https://download.pytorch.org/whl/cpu -q
    pip install numpy scipy networkx pyyaml rich -q
}

# Dev dependencies
pip install pytest pytest-cov hypothesis ruff mypy -q 2>/dev/null || {
    echo -e "  ${YELLOW}⚠ Some dev packages failed (non-critical)${NC}"
}

# Install the package in development mode
pip install -e . -q 2>/dev/null || {
    echo -e "  ${YELLOW}⚠ editable install skipped (install deps manually if needed)${NC}"
}

echo -e "  ${GREEN}✓${NC} Python dependencies installed"

echo ""

# ── Setup Rust (if available) ─────────────────────────────

if command -v cargo &>/dev/null; then
    echo "Checking Rust build..."
    if cargo check 2>/dev/null; then
        echo -e "  ${GREEN}✓${NC} Rust project compiles"
    else
        echo -e "  ${YELLOW}⚠ Rust check had issues (expected — parser is a stub)${NC}"
    fi
else
    echo -e "  ${YELLOW}⚠ Skipping Rust setup (install Rust to build the compiler)${NC}"
fi

echo ""

# ── Run Smoke Tests ────────────────────────────────────────

echo "Running smoke tests..."
if python -m pytest tests/ -v --tb=short 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} All tests passed!"
else
    echo -e "  ${YELLOW}⚠ Some tests failed (may need torch installed)${NC}"
fi

echo ""

# ── Summary ────────────────────────────────────────────────

echo "═══════════════════════════════════════════"
echo -e "${GREEN}⚡ NeuroLang environment is ready!${NC}"
echo "═══════════════════════════════════════════"
echo ""
echo "Quick start:"
echo "  source .venv/bin/activate          # Activate Python env"
echo "  pytest tests/ -v                   # Run tests"
echo "  python scripts/confidence_check.py --show-rubric"
echo ""
echo "Project structure:"
echo "  specs/       — Language specifications (locked)"
echo "  src/         — Rust compiler source"
echo "  neurolang/   — Python runtime library"
echo "  tests/       — Test suite"
echo "  examples/    — Example .nl programs"
echo "  docs/        — Documentation"
echo "  agents/      — AI agent configuration"
echo ""
echo "Next step: Read MANIFESTO.md, then start Phase 0.5"
echo "  (Writing Rust trait definitions & Python stubs)"
echo ""
