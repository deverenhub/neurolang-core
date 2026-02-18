#!/bin/bash
# ============================================================================
# NeuroLang Environment Verification
# Checks all prerequisites and reports status
# Usage: ./scripts/verify_environment.sh
# ============================================================================

set -e

GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[0;33m'
NC='\033[0m' # No Color

PASS=0
WARN=0
FAIL=0

check() {
    local name="$1"
    local cmd="$2"
    local required="$3"  # "required" or "optional"

    if eval "$cmd" > /dev/null 2>&1; then
        local version
        version=$(eval "$cmd" 2>&1 | head -1)
        echo -e "  ${GREEN}✓${NC} $name: $version"
        PASS=$((PASS + 1))
    elif [ "$required" = "required" ]; then
        echo -e "  ${RED}✗${NC} $name: NOT FOUND (required)"
        FAIL=$((FAIL + 1))
    else
        echo -e "  ${YELLOW}⚠${NC} $name: not found (optional)"
        WARN=$((WARN + 1))
    fi
}

echo "⚡ NeuroLang Environment Verification"
echo "======================================"
echo ""

echo "Core Tools:"
check "Rust compiler" "rustc --version" "required"
check "Cargo" "cargo --version" "required"
check "Python 3" "python3 --version" "required"
check "pip" "pip3 --version" "required"
check "Git" "git --version" "required"

echo ""
echo "Rust Components:"
check "rustfmt" "cargo fmt --version" "required"
check "clippy" "cargo clippy --version" "required"
check "cargo-watch" "cargo watch --version" "optional"
check "cargo-tarpaulin" "cargo tarpaulin --version" "optional"

echo ""
echo "Python Packages:"
check "torch" "python3 -c 'import torch; print(f\"PyTorch {torch.__version__}\")'" "optional"
check "numpy" "python3 -c 'import numpy; print(f\"NumPy {numpy.__version__}\")'" "optional"
check "networkx" "python3 -c 'import networkx; print(f\"NetworkX {networkx.__version__}\")'" "optional"
check "pytest" "python3 -m pytest --version" "optional"
check "ruff" "ruff --version" "optional"

echo ""
echo "GPU / CUDA:"
if command -v nvidia-smi &> /dev/null; then
    GPU_INFO=$(nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv,noheader 2>/dev/null | head -1)
    echo -e "  ${GREEN}✓${NC} NVIDIA GPU: $GPU_INFO"
    PASS=$((PASS + 1))

    check "CUDA toolkit" "nvcc --version" "optional"

    if python3 -c "import torch; print(torch.cuda.is_available())" 2>/dev/null | grep -q "True"; then
        CUDA_VER=$(python3 -c "import torch; print(torch.version.cuda)" 2>/dev/null)
        echo -e "  ${GREEN}✓${NC} PyTorch CUDA: $CUDA_VER"
        PASS=$((PASS + 1))
    else
        echo -e "  ${YELLOW}⚠${NC} PyTorch CUDA: not available (CPU mode will be used)"
        WARN=$((WARN + 1))
    fi
else
    echo -e "  ${YELLOW}⚠${NC} No NVIDIA GPU detected (CPU mode will be used)"
    WARN=$((WARN + 1))
fi

echo ""
echo "Docker:"
check "Docker" "docker --version" "optional"
check "Docker Compose" "docker compose version" "optional"

echo ""
echo "Project Status:"
if [ -f "Cargo.toml" ]; then
    echo -e "  ${GREEN}✓${NC} Cargo.toml found"
    PASS=$((PASS + 1))
else
    echo -e "  ${RED}✗${NC} Cargo.toml not found — run from project root"
    FAIL=$((FAIL + 1))
fi

if [ -d ".git" ]; then
    BRANCH=$(git branch --show-current 2>/dev/null)
    COMMITS=$(git rev-list --count HEAD 2>/dev/null)
    echo -e "  ${GREEN}✓${NC} Git repo: branch=$BRANCH, commits=$COMMITS"
    PASS=$((PASS + 1))
else
    echo -e "  ${YELLOW}⚠${NC} Git not initialized"
    WARN=$((WARN + 1))
fi

echo ""
echo "======================================"
echo -e "Results: ${GREEN}$PASS passed${NC}, ${YELLOW}$WARN warnings${NC}, ${RED}$FAIL failed${NC}"
echo ""

if [ $FAIL -gt 0 ]; then
    echo -e "${RED}Some required tools are missing. Install them before proceeding.${NC}"
    exit 1
elif [ $WARN -gt 0 ]; then
    echo -e "${YELLOW}All required tools present. Optional tools can be installed later.${NC}"
    exit 0
else
    echo -e "${GREEN}All checks passed! Ready to build.${NC}"
    exit 0
fi
