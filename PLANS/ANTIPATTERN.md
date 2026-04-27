# ANTIPATTERN.md - Wrapper Function Violations in L1 (cuii3d-math)

**Status**: ACTIVE VIOLATION  
**Rule Source**: AGENTS.md Section 5 (Wrapper Prohibition)  
**Date**: 2026.04.25

---

## Rule Being Violated

```rust
// ❌ STRICTLY FORBIDDEN - Thin wrappers around operators
pub fn add(a: f32, b: f32) -> f32 { a + b }

// ❌ STRICTLY FORBIDDEN - Thin wrappers around glam operations  
pub fn sub_vec3(a: Vec3, b: Vec3) -> Vec3 { a - b }
```

**Allowed**: Complex logic with non-trivial computation (interpolation, easing, business rules)

**Required Fix**: Use operators (`+`, `-`, `*`, `/`) directly in calling code.

---

## File 1: crates/cuii3d-math/src/basic.rs

### Total Violations: 60+

### Category: f32 Arithmetic Wrappers (19 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add` | `fn add(a: f32, b: f32) -> f32` | `a + b` | DELETE - use `a + b` |
| `sub` | `fn sub(a: f32, b: f32) -> f32` | `a - b` | DELETE - use `a - b` |
| `mul` | `fn mul(a: f32, b: f32) -> f32` | `a * b` | DELETE - use `a * b` |
| `div` | `fn div(a: f32, b: f32) -> f32` | `a / b` | DELETE - use `a / b` |
| `min` | `fn min(a: f32, b: f32) -> f32` | `a.min(b)` | DELETE - use `a.min(b)` |
| `max` | `fn max(a: f32, b: f32) -> f32` | `a.max(b)` | DELETE - use `a.max(b)` |
| `clamp` | `fn clamp(a: f32, min: f32, max: f32) -> f32` | `a.clamp(min, max)` | DELETE - use `a.clamp(min, max)` |
| `sqrt` | `fn sqrt(a: f32) -> f32` | `a.sqrt()` | DELETE - use `a.sqrt()` |
| `sin` | `fn sin(a: f32) -> f32` | `a.sin()` | DELETE - use `a.sin()` |
| `cos` | `fn cos(a: f32) -> f32` | `a.cos()` | DELETE - use `a.cos()` |
| `powf` | `fn powf(a: f32, b: f32) -> f32` | `a.powf(b)` | DELETE - use `a.powf(b)` |
| `rem_f32` | `fn rem_f32(a: f32, b: f32) -> f32` | `a % b` | DELETE - use `a % b` |
| `gt` | `fn gt(a: f32, b: f32) -> bool` | `a > b` | DELETE - use `a > b` |
| `ge` | `fn ge(a: f32, b: f32) -> bool` | `a >= b` | DELETE - use `a >= b` |
| `le` | `fn le(a: f32, b: f32) -> bool` | `a <= b` | DELETE - use `a <= b` |
| `lt` | `fn lt(a: f32, b: f32) -> bool` | `a < b` | DELETE - use `a < b` |
| `floor_f32` | `fn floor_f32(a: f32) -> f32` | `a.floor()` | DELETE - use `a.floor()` |
| `log2_f32` | `fn log2_f32(a: f32) -> f32` | `a.log2()` | DELETE - use `a.log2()` |
| `ln` | `fn ln(a: f32) -> f32` | `a.ln()` | DELETE - use `a.ln()` |

**Before**:
```rust
pub fn add(a: f32, b: f32) -> f32 { a + b }
pub fn min(a: f32, b: f32) -> f32 { a.min(b) }
```

**After**:
```rust
// DELETED - Callers use: let c = a + b;
// DELETED - Callers use: let m = a.min(b);
```

### Category: f32 Complex (Keep These 4)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `sum_f32` | `fn sum_f32(iter: impl Iterator<Item = f32>) -> f32` | `iter.sum()` | **KEEP** - Non-trivial iterator |
| `normalize` | `fn normalize(val: f32, total: f32) -> f32` | business logic | **KEEP** - Guard against /0 |
| `weighted_sum` | `fn weighted_sum(weights: &[f32], values: &[f32]) -> f32` | zip+sum | **KEEP** - Multi-value logic |
| `normalize_to_range` | `fn normalize_to_range(val: f32, size: f32) -> f32` | clamp+scale | **KEEP** - Range mapping |

### Category: Vec2 Wrappers (5 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add_vec2` | `fn add_vec2(a: Vec2, b: Vec2) -> Vec2` | `a + b` | DELETE - use `a + b` |
| `sub_vec2` | `fn sub_vec2(a: Vec2, b: Vec2) -> Vec2` | `a - b` | DELETE - use `a - b` |
| `mul_vec2` | `fn mul_vec2(a: Vec2, b: Vec2) -> Vec2` | `a * b` | DELETE - use `a * b` |
| `div_vec2` | `fn div_vec2(a: Vec2, b: Vec2) -> Vec2` | `a / b` | DELETE - use `a / b` |
| `scale_vec2` | `fn scale_vec2(v: Vec2, s: f32) -> Vec2` | `v * s` | DELETE - use `v * s` |

### Category: Vec3 Wrappers (4 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `sub_vec3` | `fn sub_vec3(a: Vec3, b: Vec3) -> Vec3` | `a - b` | DELETE - use `a - b` |
| `mul_vec3` | `fn mul_vec3(a: Vec3, b: Vec3) -> Vec3` | `a * b` | DELETE - use `a * b` |
| `div_vec3` | `fn div_vec3(a: Vec3, b: Vec3) -> Vec3` | `a / b` | DELETE - use `a / b` |
| `add_vec3` | `fn add_vec3(a: Vec3, b: Vec3) -> Vec3` | `a + b` | DELETE - use `a + b` |

**Note**: `scale_vec3` at line 55 also exists - DELETE it.

### Category: Vec4 (Custom struct) Wrappers (7 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add_vec4` | `fn add_vec4(a: Vec4, b: Vec4) -> Vec4` | member-wise `+` | DELETE - implement `Add` trait |
| `sub_vec4` | `fn sub_vec4(a: Vec4, b: Vec4) -> Vec4` | member-wise `-` | DELETE - implement `Sub` trait |
| `mul_vec4` | `fn mul_vec4(a: Vec4, b: Vec4) -> Vec4` | member-wise `*` | DELETE - implement `Mul` trait |
| `div_vec4` | `fn div_vec4(a: Vec4, b: Vec4) -> Vec4` | member-wise `/` | DELETE - implement `Div` trait |
| `scale_vec4` | `fn scale_vec4(v: Vec4, s: f32) -> Vec4` | member-wise `*` | DELETE - implement `Mul<f32>` |
| `vec4_new` | `fn vec4_new(x: f32, y: f32, z: f32, w: f32) -> Vec4` | struct init | DELETE - use `Vec4 { ... }` |
| `vec4_from_array` | `fn vec4_from_array(a: [f32; 4]) -> Vec4` | array→struct | DELETE - inline conversion |

### Category: u32 Wrappers (7 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add_u32` | `fn add_u32(a: u32, b: u32) -> u32` | `a + b` | DELETE - use `a + b` |
| `sub_u32` | `fn sub_u32(a: u32, b: u32) -> u32` | `a - b` | DELETE - use `a - b` |
| `mul_u32` | `fn mul_u32(a: u32, b: u32) -> u32` | `a * b` | DELETE - use `a * b` |
| `div_u32` | `fn div_u32(a: u32, b: u32) -> u32` | `a / b` | DELETE - use `a / b` |
| `div_ceil_u32` | `fn div_ceil_u32(a: u32, b: u32) -> u32` | `(a + b - 1) / b` | **KEEP** - Non-trivial formula |
| `gt_u32` | `fn gt_u32(a: u32, b: u32) -> bool` | `a > b` | DELETE - use `a > b` |
| `eq_u32` | `fn eq_u32(a: u32, b: u32) -> bool` | `a == b` | DELETE - use `a == b` |

### Category: u64 Wrappers (5 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add_u64` | `fn add_u64(a: u64, b: u64) -> u64` | `a + b` | DELETE - use `a + b` |
| `sub_u64` | `fn sub_u64(a: u64, b: u64) -> u64` | `a - b` | DELETE - use `a - b` |
| `mul_u64` | `fn mul_u64(a: u64, b: u64) -> u64` | `a * b` | DELETE - use `a * b` |
| `div_u64` | `fn div_u64(a: u64, b: u64) -> u64` | `a / b` | DELETE - use `a / b` |
| `ge_u64` | `fn ge_u64(a: u64, b: u64) -> bool` | `a >= b` | DELETE - use `a >= b` |

### Category: usize Wrappers (8 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `add_usize` | `fn add_usize(a: usize, b: usize) -> usize` | `a + b` | DELETE - use `a + b` |
| `sub_usize` | `fn sub_usize(a: usize, b: usize) -> usize` | `a - b` | DELETE - use `a - b` |
| `mul_usize` | `fn mul_usize(a: usize, b: usize) -> usize` | `a * b` | DELETE - use `a * b` |
| `div_usize` | `fn div_usize(a: usize, b: usize) -> usize` | `a / b` | DELETE - use `a / b` |
| `gt_usize` | `fn gt_usize(a: usize, b: usize) -> bool` | `a > b` | DELETE - use `a > b` |
| `lt_usize` | `fn lt_usize(a: usize, b: usize) -> bool` | `a < b` | DELETE - use `a < b` |
| `eq_usize` | `fn eq_usize(a: usize, b: usize) -> bool` | `a == b` | DELETE - use `a == b` |
| `ne_usize` | `fn ne_usize(a: usize, b: usize) -> bool` | `a != b` | DELETE - use `a != b` |

### Category: f64 Wrappers (6 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `div_f64` | `fn div_f64(a: f64, b: f64) -> f64` | `a / b` | DELETE - use `a / b` |
| `sub_f64` | `fn sub_f64(a: f64, b: f64) -> f64` | `a - b` | DELETE - use `a - b` |
| `mul_f64` | `fn mul_f64(a: f64, b: f64) -> f64` | `a * b` | DELETE - use `a * b` |
| `clamp_f64` | `fn clamp_f64(a: f64, min: f64, max: f64) -> f64` | `a.clamp(...)` | DELETE - use `a.clamp(...)` |
| `ge_f64` | `fn ge_f64(a: f64, b: f64) -> bool` | `a >= b` | DELETE - use `a >= b` |
| `le_f64` | `fn le_f64(a: f64, b: f64) -> bool` | `a <= b` | DELETE - use `a <= b` |

### Category: Misc Boolean/Logic Wrappers (5 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `and` | `fn and(a: bool, b: bool) -> bool` | `a && b` | DELETE - use `a && b` |
| `or` | `fn or(a: bool, b: bool) -> bool` | `a \|\| b` | DELETE - use `a \|\| b` |
| `not` | `fn not(a: bool) -> bool` | `!a` | DELETE - use `!a` |
| `eq_u8` | `fn eq_u8(a: u8, b: u8) -> bool` | `a == b` | DELETE - use `a == b` |
| `eq_str` | `fn eq_str(a: &str, b: &str) -> bool` | `a == b` | DELETE - use `a == b` |
| `ne_str` | `fn ne_str(a: &str, b: &str) -> bool` | `a != b` | DELETE - use `a != b` |

### Category: Misc Utilities (4 functions)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `square` | `fn square(x: u32) -> usize` | cast*cast | DELETE - inline `(x as usize) * (x as usize)` |
| `index_3d` | `fn index_3d(x, y, z, w, h: u32) -> usize` | formula | **KEEP** - Non-trivial formula |
| `mip_level_count` | `fn mip_level_count(w, h, max: u32) -> u32` | log2+min | **KEEP** - Domain-specific logic |
| `calculate_rgba_block_idx` | `fn calculate_rgba_block_idx(x, y, w: u32) -> usize` | formula | **KEEP** - Domain formula |

---

## File 2: crates/cuii3d-math/src/geometry/vec.rs

### Total Violations: 5

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `sub` | `fn sub(a: Vec3, b: Vec3) -> Vec3` | `a - b` | DELETE - use `a - b` |
| `add` | `fn add(a: Vec3, b: Vec3) -> Vec3` | `a + b` | DELETE - use `a + b` |
| `mul_scalar` | `fn mul_scalar(a: Vec3, b: f32) -> Vec3` | `a * b` | DELETE - use `a * b` |
| `div_scalar` | `fn div_scalar(a: Vec3, b: f32) -> Vec3` | `a / b` | DELETE - use `a / b` |
| `is_near` | `fn is_near(current: Vec3, target: Vec3, threshold: f32) -> bool` | `distance < threshold` | **KEEP** - Non-trivial logic |

### Functions to KEEP (complex logic)

| Function | Signature | Pattern | Fix |
|----------|-----------|---------|-----|
| `flee` | `fn flee(pos: Vec3, target: Vec3) -> Vec3` | `(pos - target).normalize()` | **KEEP** - AI behavior |
| `integrate_pos` | `fn integrate_pos(pos: Vec3, vel: Vec3, dt: f32) -> Vec3` | `pos + vel * dt` | **KEEP** - Physics integration |

---

## Deletion Commands

### basic.rs

```bash
# Remove lines 14-33 (f32 wrappers + sum_f32)
sed -i '14,33d' crates/cuii3d-math/src/basic.rs

# OR manually delete these functions (lines reference original file):
# Lines 14-17: add, sub, mul, div
# Lines 18-19: min, max
# Line 20: clamp
# Lines 21-24: sqrt, sin, cos, powf
# Lines 25-29: rem_f32, gt, ge, le, lt
# Lines 30-33: floor_f32, log2_f32, ln, sum_f32

# Vec3 wrappers (lines 55-61 after f32 deletion, originally 59-61)
# scale_vec3 (line 55), add_vec3 (line 59), sub_vec3 (line 98), mul_vec3 (line 99), div_vec3 (line 100)

# u32 wrappers (lines 65-71)
# u64 wrappers (lines 74-78)
# usize wrappers (lines 81-88)
# Vec2 wrappers (lines 91-95)
# Vec4 wrappers (lines 103-123)
# f64 wrappers (lines 139-144)
# Misc bool/str (lines 147-152)
```

### vec.rs

```bash
# Remove operator wrappers, keep is_near, flee, integrate_pos
# Delete: sub (line 6), add (line 11), mul_scalar (line 16), div_scalar (line 21)
# Keep: is_near (line 26), flee (line 31), integrate_pos (line 36)
```

---

## Summary Table

| File | DELETE | KEEP |
|------|--------|------|
| basic.rs | 52 | 8 (`sum_f32`, `normalize`, `weighted_sum`, `normalize_to_range`, `div_ceil_u32`, `index_3d`, `mip_level_count`, `calculate_rgba_block_idx`) |
| geometry/vec.rs | 4 | 3 (`is_near`, `flee`, `integrate_pos`) |
| **TOTAL** | **56** | **11** |

---

## Verification After Fix

```bash
# Run wrapper check hook
bash PLANS/hooks/check_wrappers.sh

# Expected: No matches
```

---

## Notes

1. **Vec4 trait implementations**: Instead of wrapper functions, implement `Add`, `Sub`, `Mul`, `Div` traits for the custom `Vec4` struct.

2. **Cross-file references**: After deletion, search for usages in L2 crates:
   ```bash
   grep -r "cuii3d_math::" --include="*.rs" crates/*/src/
   ```

3. **MAP/ sync**: After deleting functions, remove corresponding entries from `MAP/L1.md`.