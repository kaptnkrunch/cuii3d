# Cuii3D Architectural & Performance Master Plan

This document outlines the transition of the Cuii3D engine from its current granular crate structure to a unified, high-performance architecture capable of supporting massive simulations and cutting-edge dynamics.

## 🎯 High-Level Goals
- **Reduce Crate Overhead**: Consolidate L2 services to streamline dependencies.
- **Maximize Throughput**: Transition to Archetype-based ECS for cache locality.
- **Zero CPU-Bound Rendering**: Implement GPU-Driven Indirect rendering.
- **Extensible Simulation**: Establish a "Solver" pattern for easy addition of water dynamics, advanced physics, etc.

---

## 🛠 Phase 1: L2 Crate Unification (The "Modular Blob")
*Goal: Reduce the number of L2 crates while maintaining strict internal modularity.*

### 1.1 Shadowing & Re-exporting
- [ ] Create `crates/cuii3d-sim` (Unified Simulation)
- [ ] Create `crates/cuii3d-engine` (Unified Framework)
- [ ] Create `crates/cuii3d-net` (Unified Networking)
- [ ] Implement `pub use` in new crates to shadow symbols from:
    - `cuii3d-sim` $\leftarrow$ `world`, `physics`, `ai`
    - `cuii3d-engine` $\leftarrow$ `render`, `assets`, `generative`, `audio`, `scripting`, `profiler`
    - `cuii3d-net` $\leftarrow$ `net`, `gateway`
- [ ] Update `cuii3d-client` and `cuii3d-server` to depend on unified crates.
- [ ] Verify workspace compilation: `cargo check --workspace`.

### 1.2 Physical Migration
- [ ] Move source files from old crates into the new unified structures:
    - `crates/cuii3d-ai/src/*` $\rightarrow$ `crates/cuii3d-sim/src/ai/`
    - `crates/cuii3d-physics/src/*` $\rightarrow$ `crates/cuii3d-sim/src/physics/`
    - `crates/cuii3d-world/src/*` $\rightarrow$ `crates/cuii3d-sim/src/world/`
    - (Repeat for `cuii3d-engine` and `cuii3d-net` components)
- [ ] Update internal module declarations (`mod.rs`) and import paths.
- [ ] Resolve dependency conflicts in the unified `Cargo.toml` files.

### 1.3 Cleanup
- [ ] Remove legacy L2 crate directories.
- [ ] Remove redundant entries from workspace `Cargo.toml`.
- [ ] Run `cargo check --workspace` to ensure zero regressions.

---

## 🚀 Phase 2: ECS Archetype Migration
*Goal: Move from HashMap-based storage to contiguous memory blocks.*

### 2.1 Archetype Design
- [ ] Define `Archetype` structure (Component bitmask + Table of contiguous arrays).
- [ ] Implement `ArchetypeGraph` for efficient entity migration between archetypes (e.g., adding/removing components).
- [ ] Implement `Query` system that iterates over matching archetypes via slices (`&[T]`).

### 2.2 Integration
- [ ] Replace `World::component_storages` with the Archetype system.
- [ ] Migrate `World::insert`, `World::get`, and `World::remove` to use archetype tables.
- [ ] Update all existing simulation systems (Wildlife, Physics) to use the new slice-based queries.
- [ ] **Verification**: Compare iteration time for $10^5$ entities vs. legacy system.

---

## 🎮 Phase 3: GPU-Driven Rendering Pipeline
*Goal: Move visibility and draw submission to the GPU.*

### 3.1 Global Resource Transition
- [ ] Replace per-entity `UniformBuffer` updates with a global `InstanceStorageBuffer` (SSBO).
- [ ] Implement a structured `InstanceData` layout (Transform, MaterialID, BoundingBox).

### 3.2 Compute Culling
- [ ] Write a **Culling Compute Shader**:
    - Input: Global Instance Buffer + Camera Frustum.
    - Output: Visible Instance Indices + `DrawIndexedIndirect` arguments.
- [ ] Implement GPU-side frustum culling and (optionally) occlusion culling.

### 3.3 Multi-Draw Indirect (MDI)
- [ ] Transition `MeshRenderer` from `draw_indexed` to `draw_indexed_indirect`.
- [ ] Implement a system to group similar meshes into single indirect batches.
- [ ] **Verification**: Measure CPU frame time reduction and draw call count.

---

## 🌊 Phase 4: Scalable Simulation Framework
*Goal: Ensure pluggability for future solvers (Water, Advanced Dynamics).*

### 4.1 The Solver Pattern
- [ ] Define a `SimulationSolver` trait with standard `update(world, dt)` interfaces.
- [ ] Implement a `SolverRegistry` in `cuii3d-sim` to orchestrate execution order.
- [ ] Decouple "Core Simulation" (Entity management) from "Solver Logic" (Math/Physics).

### 4.2 Prototype: Water Dynamics Plug-in
- [ ] Create a `water` module in `cuii3d-sim`.
- [ ] Implement a basic Shallow Water Equation (SWE) or SPH solver as a `SimulationSolver`.
- [ ] Integrate water-entity interaction via the ECS Archetype system.

---

## ✅ Final Success Criteria
- [ ] **L2 Consolidation**: Crate count reduced, DAG layers strictly maintained.
- [ ] **Memory Efficiency**: Component iteration is cache-contiguous.
- [ ] **CPU Relief**: Rendering draw calls reduced to $O(1)$ per batch.
- [ ] **Extensibility**: Adding a new simulation model requires zero changes to the core engine loop.
- [ ] **Stability**: All `PLANS/hooks/` (DAG, POD, Domain) and `cargo check` pass.
