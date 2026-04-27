# Main Menu Title Scene: Atmospheric Entrance

## Goal
Create a high-fidelity, atmospheric background for the Main Menu that serves as the user's first interaction with the world. The scene must be performant, visually stunning, and structurally perfect to avoid technical debt.

## 1. Architectural Foundation (Zero Debt)
### Non-Blocking Initialization
- **Surgical Fix**: Replace `block_on` in `AppRunner::resumed` with an async initialization state machine.
- **State Transition**: `Uninitialized` $\to$ `Loading` $\to$ `Ready`.
- **Constraint**: The winit event loop must never be blocked; loading happens on the Tokio runtime.

### Scene Encapsulation
- **Structure**: The Title Scene will be implemented as a distinct module with a clean `update()` and `render()` interface.
- **L3 Boundary**: All interactions with L2 services (Physics, AI, World) must flow through the established Gateway/Service patterns to maintain DAG integrity.

## 2. Atmospheric Systems (Production Grade)
### Generative SDF Environment
- **Terrain**: Seed-based, high-detail SDF terrain.
- **Water (SDF-Interface)**:
    - Implementation: Global water level + SDF "Water Ribbons" (rivers/oceans).
    - **Future-Proofing**: The water system will be implemented behind a `WaterSimulation` trait. This ensures that when "Advanced Water Physics" (Fluid Sim) is ready, it can be swapped in without touching the Scene logic.
- **Interaction**: Water automatically extinguishes combustion cells.

### Dynamic Combustion & Weather
- **Weather-Driven Combustion**: 
    - `precipitation` $\to$ Direct suppression of heat and fuel.
    - `wind` $\to$ Vector-driven fire spread.
- **Thermal Feedback**: Combustion temperature maps feed back into the weather system to generate local thermal air currents (buoyancy plumes).
- **Visuals**: Integration with `PostStack` for heat shimmer and smoke.

### Ambient Wildlife & Lattice AI
- **System**: `NeuralCA` for the Lattice AI.
- **Separation of Concerns**: Strict isolation between `LatticeNeeds` and Wildlife needs.
- **Behavior**: Ambient wildlife will exhibit "thirst" behavior, navigating toward the nearest Water SDF.

## 3. Rigorous Verification (TDD)
No feature is "done" until it passes a behavioral test:
- [ ] **Deadlock Test**: AppRunner transitions to `Ready` without freezing the window.
- [ ] **Weather Linkage**: Precipitation $\to$ Combustion temp drop $\to$ Extinguished.
- [ ] **Wind Linkage**: Wind vector $\to$ Asymmetric fire spread.
- [ ] **Wildlife Logic**: Dehydrated entity $\to$ Valid path toward Water SDF.
- [ ] **SDF Integration**: Water level height $\to$ Combustion cell extinguished.

## 🗒️ Sidenote: Advanced Water Physics
- **Status**: Research phase. 
- **Integration Strategy**: The `WaterSimulation` trait used in this scene acts as the integration point for the future fluid solver.
