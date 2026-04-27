#!/bin/bash
# check_l1_domain.sh - Verify L1 contains no domain keywords
# MANDATORY: Run before every commit

set -e

echo "=== L1 Domain Purge Check ==="

CRATES="crates"
FAIL=0

# Domain keywords forbidden in L1
DOMAIN_KEYWORDS="Player|Wildlife|Faction|Harvest|Killed|Aggro|Hunger|Thirst|Fire|Ecosystem|Biome|Combat|Damage|Health|Weapon|Projectile|Score|Streak|Kill|Death"

echo "[L1] Checking cuii3d-math for domain keywords..."
MATCHES=$(grep -rE "$DOMAIN_KEYWORDS" "$CRATES/cuii3d-math/src" 2>/dev/null || true)
if [ -n "$MATCHES" ]; then
    echo "  ❌ L1 math contains domain keywords:"
    echo "$MATCHES" | head -5
    FAIL=1
else
    echo "  ✓ L1 math: No domain keywords"
fi

echo "[L1] Checking cuii3d-ecs for domain keywords..."
MATCHES=$(grep -rE "$DOMAIN_KEYWORDS" "$CRATES/cuii3d-ecs/src" 2>/dev/null || true)
if [ -n "$MATCHES" ]; then
    echo "  ❌ L1 ecs contains domain keywords:"
    echo "$MATCHES" | head -5
    FAIL=1
else
    echo "  ✓ L1 ecs: No domain keywords"
fi

if [ "$FAIL" -eq 1 ]; then
    echo "❌ Domain check FAILED"
    exit 1
fi

echo "✓ All domain checks passed"
exit 0