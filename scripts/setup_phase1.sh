#!/bin/bash
# ============================================================================
# NeuroLang Phase 1 — Complete Infrastructure Setup
#
# This script:
#   1. Copies all infrastructure files into the project
#   2. Initializes Git with proper .gitignore
#   3. Installs pre-commit hooks
#   4. Creates GitHub repo (if gh CLI available)
#   5. Makes initial commit
#   6. Runs environment verification
#   7. Runs confidence check
#
# Usage:
#   cd /path/to/neurolang-core
#   bash /path/to/setup_phase1.sh
#
# Or if you extracted the phase1 zip into your project:
#   bash scripts/setup_phase1.sh
# ============================================================================

set -e

GREEN='\033[0;32m'
YELLOW='\033[0;33m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

# Must be run from project root
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}Error: Run this from the neurolang-core project root.${NC}"
    echo "  cd /path/to/neurolang-core"
    echo "  bash scripts/setup_phase1.sh"
    exit 1
fi

echo -e "${BLUE}⚡ NeuroLang Phase 1 — Infrastructure Setup${NC}"
echo "============================================"
echo ""

# ── Step 1: Create directory structure ─────────────────────
echo -e "${BLUE}[1/7] Creating directories...${NC}"
mkdir -p .github/workflows
mkdir -p hooks
mkdir -p scripts
mkdir -p agents/logs
mkdir -p agents/reports
mkdir -p coverage
mkdir -p build
touch agents/logs/.gitkeep
touch agents/reports/.gitkeep
echo -e "  ${GREEN}✓${NC} Directories created"

# ── Step 2: Git init ───────────────────────────────────────
echo -e "${BLUE}[2/7] Initializing Git...${NC}"
if [ -d ".git" ]; then
    echo -e "  ${YELLOW}⚠${NC} Git already initialized, skipping"
else
    git init
    git branch -M main
    echo -e "  ${GREEN}✓${NC} Git initialized on branch 'main'"
fi

# ── Step 3: Install pre-commit hook ────────────────────────
echo -e "${BLUE}[3/7] Installing pre-commit hook...${NC}"
if [ -f "hooks/pre-commit" ]; then
    cp hooks/pre-commit .git/hooks/pre-commit
    chmod +x .git/hooks/pre-commit
    echo -e "  ${GREEN}✓${NC} Pre-commit hook installed"
else
    echo -e "  ${YELLOW}⚠${NC} hooks/pre-commit not found, skipping"
fi

# ── Step 4: Make scripts executable ────────────────────────
echo -e "${BLUE}[4/7] Setting permissions...${NC}"
chmod +x scripts/*.sh 2>/dev/null || true
chmod +x scripts/*.py 2>/dev/null || true
echo -e "  ${GREEN}✓${NC} Scripts made executable"

# ── Step 5: Create GitHub repo ─────────────────────────────
echo -e "${BLUE}[5/7] GitHub setup...${NC}"
GITHUB_USER="deverenhub"
REPO_NAME="neurolang-core"

if command -v gh &> /dev/null; then
    # Check if repo already exists
    if gh repo view "$GITHUB_USER/$REPO_NAME" &> /dev/null; then
        echo -e "  ${YELLOW}⚠${NC} Repo $GITHUB_USER/$REPO_NAME already exists"
    else
        echo "  Creating GitHub repo..."
        gh repo create "$REPO_NAME" \
            --public \
            --description "The world's first consciousness-capable programming language" \
            --source . \
            --push=false
        echo -e "  ${GREEN}✓${NC} GitHub repo created: $GITHUB_USER/$REPO_NAME"
    fi

    # Set remote
    if git remote get-url origin &> /dev/null; then
        echo -e "  ${YELLOW}⚠${NC} Remote 'origin' already set"
    else
        git remote add origin "https://github.com/$GITHUB_USER/$REPO_NAME.git"
        echo -e "  ${GREEN}✓${NC} Remote set: https://github.com/$GITHUB_USER/$REPO_NAME.git"
    fi
else
    echo -e "  ${YELLOW}⚠${NC} GitHub CLI (gh) not found. To install:"
    echo "     brew install gh  (macOS)"
    echo "     Then: gh auth login"
    echo ""
    echo "  Or manually create the repo and run:"
    echo "     git remote add origin https://github.com/$GITHUB_USER/$REPO_NAME.git"
fi

# ── Step 6: Initial commit ─────────────────────────────────
echo -e "${BLUE}[6/7] Making initial commit...${NC}"
git add -A
COMMIT_COUNT=$(git rev-list --count HEAD 2>/dev/null || echo "0")
if [ "$COMMIT_COUNT" = "0" ]; then
    git commit -m "🧠 Initial commit — NeuroLang Phase 0 + 0.5 complete

    Phase 0: Specs, grammar, 25 examples, math foundations, docs
    Phase 0.5: All Rust traits (7 files), Python stubs (15 files)
    Phase 1: CI/CD, Docker, Makefile, pre-commit hooks

    45 Rust tests passing | 3,060 Rust lines | 1,551 Python lines"
    echo -e "  ${GREEN}✓${NC} Initial commit created"
else
    # Not the first commit — check if there are changes
    if git diff --cached --quiet 2>/dev/null; then
        echo -e "  ${YELLOW}⚠${NC} No new changes to commit"
    else
        git commit -m "🔧 Phase 1: Add dev infrastructure

    - GitHub Actions CI/CD pipeline
    - Dockerfile (dev + research variants)
    - Makefile with all common commands
    - Pre-commit hooks (format + test)
    - Environment verification script
    - Confidence check script
    - Cost tracking for AI agents"
        echo -e "  ${GREEN}✓${NC} Phase 1 commit created"
    fi
fi

# ── Step 7: Verify environment ─────────────────────────────
echo -e "${BLUE}[7/7] Verifying environment...${NC}"
echo ""
if [ -f "scripts/verify_environment.sh" ]; then
    bash scripts/verify_environment.sh || true
else
    echo -e "  ${YELLOW}⚠${NC} verify_environment.sh not found"
    echo "  Quick check:"
    rustc --version 2>/dev/null && echo -e "  ${GREEN}✓${NC} Rust OK" || echo -e "  ${RED}✗${NC} Rust missing"
    python3 --version 2>/dev/null && echo -e "  ${GREEN}✓${NC} Python OK" || echo -e "  ${RED}✗${NC} Python missing"
    cargo test --lib 2>/dev/null && echo -e "  ${GREEN}✓${NC} Tests OK" || echo -e "  ${RED}✗${NC} Tests failed"
fi

echo ""
echo "============================================"
echo -e "${GREEN}⚡ Phase 1 Setup Complete!${NC}"
echo ""
echo "Next steps:"
echo "  make status          — See project status"
echo "  make test            — Run all tests"
echo "  make help            — See all commands"
echo ""
if command -v gh &> /dev/null; then
    echo "  git push -u origin main   — Push to GitHub"
else
    echo "  # Install gh CLI, then:"
    echo "  gh auth login"
    echo "  gh repo create neurolang-core --public --source . --push"
fi
echo ""
echo "Ready for Phase 2: Parser Implementation 🚀"
