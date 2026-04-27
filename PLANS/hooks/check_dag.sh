#!/bin/bash
# check_dag.sh - Verify no layer boundary violations
# MANDATORY: Run before every commit

set -e

echo "=== DAG Layer Check ==="

CRATES="crates"
FAIL=0

# Check L0 (cuii3d-common): must have 0 external dependencies (except serde)
echo "[L0] Checking cuii3d-common dependencies..."
DEPS=$(sed -n '/^\[dependencies\]/,/^\[/p' "$CRATES/cuii3d-common/Cargo.toml" | grep '=' | grep -vE '\[dependencies\]|serde' | wc -l)
if [ "$DEPS" -gt 0 ]; then
    echo "  ❌ L0 has $DEPS dependencies (must be 0)"
    FAIL=1
else
    echo "  ✓ L0: 0 dependencies"
fi

# Check L1 (cuii3d-math): must not depend on L2/L3
echo "[L1] Checking cuii3d-math dependencies..."
if grep -q "cuii3d-world\|cuii3d-client\|cuii3d-server\|cuii3d-ai" "$CRATES/cuii3d-math/Cargo.toml"; then
    echo "  ❌ L1 cuii3d-math depends on L2/L3"
    FAIL=1
else
    echo "  ✓ L1 math: no L2/L3 deps"
fi

# Check L1 (cuii3d-ecs): must not depend on L2/L3
echo "[L1] Checking cuii3d-ecs dependencies..."
if grep -q "cuii3d-world\|cuii3d-client\|cuii3d-server\|cuii3d-ai" "$CRATES/cuii3d-ecs/Cargo.toml"; then
    echo "  ❌ L1 ecs depends on L2/L3"
    FAIL=1
else
    echo "  ✓ L1 ecs: no L2/L3 deps"
fi

# Check cuii3d-ecs should NOT depend on cuii3d-math (L1->L1 is forbidden)
echo "[L1] Checking cuii3d-ecs -> cuii3d-math..."
if grep -q "cuii3d-math" "$CRATES/cuii3d-ecs/Cargo.toml"; then
    echo "  ❌ L1 ecs depends on L1 math (L1->L1 forbidden)"
    FAIL=1
else
    echo "  ✓ L1 ecs: no L1 math dep"
fi

if [ "$FAIL" -eq 1 ]; then
    echo "❌ DAG check FAILED"
    exit 1
fi

echo "✓ All DAG checks passed"
exit 0