# AGENTS Operational Mandate - Cuii3D Project

**Version**: 2026.04.25  
**Status**: Active

This document defines the complete behavioral and technical constraints for all agents working on the Cuii3D Project.
<!-- gitnexus:start -->
# GitNexus — Code Intelligence

This project is indexed by GitNexus as **Cuii3D** (14089 symbols, 28617 relationships, 300 execution flows). Use the GitNexus MCP tools to understand code, assess impact, and navigate safely.

> If any GitNexus tool warns the index is stale, run `npx gitnexus analyze` in terminal first.

## Always Do

- **MUST run impact analysis before editing any symbol.** Before modifying a function, class, or method, run `gitnexus_impact({target: "symbolName", direction: "upstream"})` and report the blast radius (direct callers, affected processes, risk level) to the user.
- **MUST run `gitnexus_detect_changes()` before committing** to verify your changes only affect expected symbols and execution flows.
- **MUST warn the user** if impact analysis returns HIGH or CRITICAL risk before proceeding with edits.
- When exploring unfamiliar code, use `gitnexus_query({query: "concept"})` to find execution flows instead of grepping. It returns process-grouped results ranked by relevance.
- When you need full context on a specific symbol — callers, callees, which execution flows it participates in — use `gitnexus_context({name: "symbolName"})`.

## Never Do

- NEVER edit a function, class, or method without first running `gitnexus_impact` on it.
- NEVER ignore HIGH or CRITICAL risk warnings from impact analysis.
- NEVER rename symbols with find-and-replace — use `gitnexus_rename` which understands the call graph.
- NEVER commit changes without running `gitnexus_detect_changes()` to check affected scope.

## Resources

| Resource | Use for |
|----------|---------|
| `gitnexus://repo/Cuii3D/context` | Codebase overview, check index freshness |
| `gitnexus://repo/Cuii3D/clusters` | All functional areas |
| `gitnexus://repo/Cuii3D/processes` | All execution flows |
| `gitnexus://repo/Cuii3D/process/{name}` | Step-by-step execution trace |

## CLI

| Task | Read this skill file |
|------|---------------------|
| Understand architecture / "How does X work?" | `.claude/skills/gitnexus/gitnexus-exploring/SKILL.md` |
| Blast radius / "What breaks if I change X?" | `.claude/skills/gitnexus/gitnexus-impact-analysis/SKILL.md` |
| Trace bugs / "Why is X failing?" | `.claude/skills/gitnexus/gitnexus-debugging/SKILL.md` |
| Rename / extract / split / refactor | `.claude/skills/gitnexus/gitnexus-refactoring/SKILL.md` |
| Tools, resources, schema reference | `.claude/skills/gitnexus/gitnexus-guide/SKILL.md` |
| Index, status, clean, wiki CLI commands | `.claude/skills/gitnexus/gitnexus-cli/SKILL.md` |

<!-- gitnexus:end -->

# 1. Self-Prompting System

### Task Classification Flow

1. Inspect user task for keywords
2. Classify to task_type (table below)
3. Load PROMPT/{task_type}.md
4. Parse skills from YAML frontmatter
5. Load each skill: ~/.config/opencode/skills/{skill}/SKILL.md
6. Execute following template constraints
7. Verify using check command

### Task → Template Mapping

| Task Type | Keywords | PROMPT Template | Skills |
|----------|----------|---------------|--------|
| **REFACTORING** | cleanup, declutter, simplify, consolidate | REFACTORING.md | karpathy-guidelines, systematic-debugging |
| **ADDING_FEATURES** | add, new, feature, implement | ADDING_FEATURES.md | ms-rust-skill-main, test-driven-development |
| **RESEARCH** | find, search, investigate, bug, analyze | RESEARCH.md | systematic-debugging |
| **IMPLEMENTATION** | write, code, create new | IMPLEMENTATION.md | ms-rust-skill-main, test-driven-development, karpathy-guidelines |
| **INTEGRATION** | connect, bridge, integrate, combine | INTEGRATION.md | karpathy-guidelines |
| **REUSE** | reuse, existing, find code | REUSE.md | karpathy-guidelines |
| **GENERALIZE** | abstract, generalize, make reusable | GENERALIZE.md | karpathy-guidelines, ms-rust-skill-main |
| **DEBUGGING** | bug, crash, error, fix | DEBUGGING.md | systematic-debugging, karpathy-guidelines |
| **TESTING** | test, coverage, verify | TESTING.md | test-driven-development, systematic-debugging |
| **PERFORMANCE** | optimize, performance, fast | PERFORMANCE.md | systematic-debugging |
| **ARCHITECTURE** | architecture, design, restructure | ARCHITECTURE.md | improve-codebase-architecture, karpathy-guidelines |
| **3D_GRAPHICS** | graphics, shader, procedural | 3D_GRAPHICS.md | algorithmic-art, karpathy-guidelines |
| **WORLD_DESIGN** | terrain, biome, world, level | WORLD_DESIGN.md | algorithmic-art, karpathy-guidelines |
| **RENDERING** | render, pipeline, wgpu | RENDERING.md | algorithmic-art, systematic-debugging |
| **PHYSICS** | physics, collision, dynamics | PHYSICS.md | systematic-debugging, karpathy-guidelines |
| **NETWORKING** | network, multiplayer, sync | NETWORKING.md | systematic-debugging, karpathy-guidelines |
| **AUDIO** | audio, sound, music | AUDIO.md | karpathy-guidelines |
| **GAME_DESIGN_BALANCING** | balance, mechanics, game rules | GAME_DESIGN_BALANCING.md | systematic-debugging, karpathy-guidelines |
| **UI_UX** | ui, interface, hud | UI_UX.md | frontend-design, canvas-design, karpathy |
| **ARTWORK** | art, visual, poster | ARTWORK.md | canvas-design, algorithmic-art, karpathy |
| **CONCURRENCY** | parallel, async, thread | CONCURRENCY.md | systematic-debugging, karpathy-guidelines |

### Skill Loading

After loading PROMPT template, for each skill in frontmatter:

```bash
# Load skill file
skill.load(name="~/.config/opencode/skills/{skill_name}/SKILL.md")
```

Available skills:
- Dynamic discovery: `ls ~/.config/opencode/skills/`
- Primary skills: `karpathy-guidelines`, `ms-rust-skill-main`, `test-driven-development`, `systematic-debugging`, `algorithmic-art`, `canvas-design`, `frontend-design`, `improve-codebase-architecture`
- Others are available in the skills directory.

### Uncertain Classification

If keywords match multiple templates or unclear:
1. Ask user for clarification
2. Default to: IMPLEMENTATION.md + RESEARCH.md

### Template Constraints (All Tasks)

- ❌ DO NOT create wrapper functions over operators
- ❌ DO NOT add domain keywords to L0/L1
- ❌ DO NOT bypass MAP/ search
- ✅ SEARCH MAP/ before implementation
- ✅ USE operators (+, -, *, /) directly
- ✅ Update MAP/ with new symbols

---

# 2. Layered Architecture (Siloed DAG)

**CORE PRINCIPLE**: Dependencies flow **ONLY** in one direction: **L0 → L1 → L2 → L3**

```
┌─────────────────────────────────────────────────────────────────┐
│ L3: Application (Orchestration)                                 │
│   Crates: client, server, editor                                │
│   Access: L2 Gateway only                                       │
├─────────────────────────────────────────────────────────────────┤
│ L2: Services (Coordination)                                     │
│   Crates: world, physics, ai, net, audio                        │
│   Access: L0, L1                                                │
│   Constraint: None                                              │
├─────────────────────────────────────────────────────────────────┤
│ L1: Foundation (Tools)                                          │
│   Crates: math, ecs                                             │
│   Access: L0                                                    │
│   Constraint: PURE math/machinery, no domain                    │
├─────────────────────────────────────────────────────────────────┤
│ L0: Core (Types)                                                │
│   Crate: common                                                 │
│   Access: NONE (root)                                           │
│   Constraint: Zero external dependencies                        │
└─────────────────────────────────────────────────────────────────┘
```

### L0: cuii3d-common
- **THE ROOT**. Zero dependencies.
- **Zero external dependencies**: No dependencies on other crates. `std` collections (Vec, String, HashMap) and logic are permitted.
- Shared data structures and marker types.

### L1: Foundation
- **cuii3d-math**: Pure math primitives. No domain keywords.
- **cuii3d-ecs**: Entity machinery. No domain types.

### L2: Services
- Domain logic and coordination.
- Use L1 for complex math primitives.

### L3: Application
- **Gateway Required**: All L0/L1 access via `cuii3d-gateway`.

---

# 3. Mandatory Workflow

### The Provenance Order

```
Simplify → Reuse → Generalize → Create
```

1. **Simplify**: Can the problem be solved with existing code?
2. **Reuse**: Find existing in MAP/ 
3. **Generalize**: Adapt slightly different solution
4. **Create**: NEW code only if nothing exists

### Surgicality
- Touch minimum code necessary.
- Don't improve adjacent code.
- Don't refactor unless asked.

---

# 4. Verification (Pre-Commit)

All checks MUST pass before commit:

| # | Check | Command | Abort On |
|---|-------|----------|---------|
| 1 | Workspace | `cargo check --workspace` | Any error |
| 2 | DAG Layers | `bash PLANS/hooks/check_dag.sh` | Violation |
| 3 | L0 POD | `bash PLANS/hooks/check_pod.sh` | Any match |
| 4 | L1 Domain | `bash PLANS/hooks/check_l1_domain.sh` | Any match |
| 5 | Wrappers | `bash PLANS/hooks/check_wrappers.sh` | Detection |
| 6 | MAP Sync | Check new symbols in MAP/ | Missing |

**Install hooks**:
```bash
cd /home/crunch/vault/Cuii3D/.git/hooks
ln -s ../../PLANS/hooks/pre-commit pre-commit
chmod +x pre-commit
```

---

# 5. Wrapper Prohibition

### STRICTLY FORBIDDEN

```rust
// ❌ BAD - Wrapper around operator
pub fn add(a: f32, b: f32) -> f32 { a + b }

// ❌ BAD - Wrapper around glam
pub fn vec3_add(a: Vec3, b: Vec3) -> Vec3 { a + b }
```

### REQUIRED

```rust
// ✅ GOOD - Direct operator
let c = a + b;

// ✅ GOOD - Complex logic (non-trivial)
pub fn lerp_extrapolate(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    // Includes extrapolation, easing
    a + (b - a) * t.powf(2.0)
}
```

---

# 6. MAP/ Directory

### MANDATORY: Search Before Implementation

Before ANY code change:
1. Search MAP/L0.md for types
2. Search MAP/L1.md for math functions  
3. Search MAP/L2.md for services
4. Search MAP/L3.md for APIs

### Update Protocol

- Any new `pub fn`, `pub struct`, `pub enum` → Add to MAP/
- Any removal → Remove from MAP/
- Same commit required

---


# 7. Reference

### Key Commands

```bash
# Workspace check
cargo check --workspace

# Run pre-commit hooks (full)
bash PLANS/hooks/pre-commit

# Individual checks
bash PLANS/hooks/check_dag.sh      # Layer violations
bash PLANS/hooks/check_pod.sh       # L0 POD
bash PLANS/hooks/check_l1_domain.sh  # Domain keywords
bash PLANS/hooks/check_wrappers.sh # Wrapper detection
```

### Key Files

| File/Dir | Purpose |
|----------|---------|
| MAP/L0.md | L0 type catalog |
| MAP/L1.md | L1 function catalog |
| MAP/L2.md | L2 service catalog |
| MAP/L3.md | L3 API catalog |
| PROMPT/*.md | Task templates |
| PLANS/hooks/ | Pre-commit scripts |
| crates/ | Source code |

### Crate Layer Assignment

| Crate | Layer | Notes |
|-------|-------|-------|
| cuii3d-common | L0 | POD types only |
| cuii3d-math | L1 | Pure math |
| cuii3d-ecs | L1 | Entity machinery |
| cuii3d-world | L2 | World services |
| cuii3d-physics | L2 | Rapier wrapper |
| cuii3d-ai | L2 | AI systems |
| cuii3d-net | L2 | Networking |
| cuii3d-audio | L2 | Audio |
| cuii3d-client | L3 | Application |
| cuii3d-server | L3 | Application |
| cuii3d-gateway | L2 | Bridge |

---

# 8. Forbidden Patterns

| Pattern | Example | Fix |
|---------|---------|-----|
| L3 → L0 direct | `use cuii3d_common::*` | Use Gateway |
| L1 domain | `Player` in math | Move to L2 |
| Wrapper | `fn add(a,b){a+b}` | Use operator |
| Circular | A→B→A | Break cycle |

---

# 9. Success Criteria

A task is complete when:

- [ ] `cargo check --workspace` passes
- [ ] All pre-commit hooks pass
- [ ] MAP/ updated (if symbols changed)
- [ ] No forbidden patterns detected
- [ ] Templates followed
- [ ] Skills loaded (from frontmatter)
