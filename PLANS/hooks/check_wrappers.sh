#!/bin/bash
# check_wrappers.sh - Detect thin wrapper functions
# MANDATORY: Run before every commit

set -e

echo "=== Wrapper Detection Check ==="

CRATES="crates"
FAIL=0
WARN=0

# Functions that just call another function or operator
# Pattern: pub fn name(args) -> ReturnType { expr_with_no_complexity }
# Exclude: trait methods, #[inline], complex logic (match, if, for, while, loop)

echo "[CHECKING] Analyzing wrapper patterns..."

# Check for thin operator wrappers in cuii3d-math
echo "[L1] Checking math crate for operator wrappers..."
WRAPPERS=$(grep -rE "^pub fn (add|sub|mul|div|min|max|clamp|sqrt|sin|cos|powf|rem|gt|ge|le|lt|floor|log2|ln)\s*\(" "$CRATES/cuii3d-math/src" 2>/dev/null || true)
if [ -n "$WRAPPERS" ]; then
    echo "  ⚠️  Found operator wrappers in math (should use operators directly):"
    echo "$WRAPPERS" | head -10
    FAIL=1
fi

# Check for glam delegation (vec3_add, vec3_sub, etc.)
echo "[L1] Checking for glam delegation wrappers..."
GlamDelegates=$(grep -rE "^pub fn (add_vec3|sub_vec3|mul_vec3|div_vec3|scale_vec3|add_vec2|sub_vec2|mul_vec2|div_vec2|scale_vec2)\s*\(" "$CRATES/cuii3d-math/src" 2>/dev/null || true)
if [ -n "$GlamDelegates" ]; then
    echo "  ⚠️  Found glam delegation wrappers (should use glam operators directly):"
    echo "$GlamDelegates" | head -10
    FAIL=1
fi

# Check L2/L3 for unnecessary wrappers
echo "[L2/L3] Checking for layer violations..."
L2L3=$(grep -rE "^pub fn .*\{.*\+.*\}|^pub fn .*\{.*glam::" "$CRATES/cuii3d-world/src" "$CRATES/cuii3d-client/src" "$CRATES/cuii3d-server/src" 2>/dev/null | grep -v "glam::" | head -5 || true)
# Simplified check - just warn on potential operator usage in L2/L3
if grep -rq "pub fn .*==.*a \+ b\|pub fn .*==.*a - b" "$CRATES/cuii3d-world/src" 2>/dev/null; then
    echo "  ⚠️  Possible operator wrapping in L2/L3 (should delegate to L1)"
    WARN=$((WARN + 1))
fi

if [ "$FAIL" -eq 1 ]; then
    echo "❌ Wrapper check FAILED"
    exit 1
fi

if [ "$WARN" -gt 0 ]; then
    echo "⚠️  $WARN warnings found"
fi

echo "✓ No prohibited wrappers found"
exit 0