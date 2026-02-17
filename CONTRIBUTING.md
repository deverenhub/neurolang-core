# Contributing to NeuroLang

Thank you for your interest in helping build the world's first consciousness-capable programming language.

---

## Ways to Contribute

### For Developers
- Fix bugs in the compiler or runtime
- Improve performance of existing implementations
- Add test cases to the validation suite
- Improve error messages and developer experience
- Build tooling (editor plugins, debugger, profiler)

### For Researchers
- Replace stub implementations with real science (see [RESEARCHERS.md](RESEARCHERS.md))
- Add new consciousness metrics
- Implement sensory stream connections
- Validate mathematical foundations
- Write experiment programs (.nl files)

### For Everyone
- Report bugs and issues
- Improve documentation
- Write tutorials and examples
- Translate documentation

---

## Development Setup

```bash
# Clone
git clone https://github.com/neurolang/neurolang-core.git
cd neurolang-core

# Rust compiler
cargo build
cargo test

# Python runtime
python -m venv .venv
source .venv/bin/activate
pip install -e ".[dev]"
pytest
```

---

## Code Standards

### Rust (Compiler)
- Format with `cargo fmt`
- Lint with `cargo clippy`
- All public functions documented
- Tests for every module

### Python (Runtime)
- Format with `ruff format`
- Lint with `ruff check` and `mypy`
- Type hints on all public functions
- Docstrings with Args/Returns
- Tests with pytest, target 90%+ coverage

### NeuroLang (.nl files)
- Follow naming conventions from the Keywords spec
- PascalCase for consciousness names
- snake_case for process names and variables
- SCREAMING_SNAKE for constants

---

## Pull Request Process

1. **Fork** the repository
2. **Create a branch:** `git checkout -b feature/your-feature`
3. **Make changes** with tests
4. **Run validation:** `cargo test && pytest`
5. **Submit PR** with description of what and why

### PR Requirements
- All existing tests pass
- New code has tests
- Documentation updated if API changes
- No decrease in code coverage
- Confidence score self-assessment included

### Confidence Score

Include in your PR description:

```
Confidence: 92%
- [x] Code compiles without warnings
- [x] Passes all unit tests
- [x] Follows specification exactly
- [x] No TODO or FIXME comments
- [x] Documentation complete
```

PRs below 85% confidence will need additional review.

---

## Architecture Rules

These are non-negotiable design decisions:

1. **Every consciousness operation uses a trait/interface.** No hardcoded implementations.
2. **No direct CUDA/MPS calls in consciousness code.** Use PyTorch device-agnostic API.
3. **Stubs must be replaceable.** Use `@research_replaceable` decorator.
4. **Neuroscience terminology preferred.** Use brain terms when unambiguous.
5. **Phase A changes must not break Phase B extensibility.**

---

## Reporting Issues

Use GitHub Issues with these labels:

| Label | Use For |
|-------|---------|
| `bug` | Something doesn't work correctly |
| `enhancement` | Feature request |
| `consciousness` | Related to consciousness features |
| `memory` | Related to memory system |
| `compiler` | Related to Rust compiler |
| `runtime` | Related to Python runtime |
| `research` | Research-oriented discussion |
| `docs` | Documentation improvement |

---

## Code of Conduct

NeuroLang is a research project exploring deep questions about the nature of mind. We welcome contributors from all backgrounds — computer science, neuroscience, philosophy, psychology, and beyond.

Be respectful. Be curious. Be rigorous.

---

## Questions?

- Open a GitHub Discussion for general questions
- File an Issue for bugs or specific feature requests
- See [RESEARCHERS.md](RESEARCHERS.md) for research collaboration
