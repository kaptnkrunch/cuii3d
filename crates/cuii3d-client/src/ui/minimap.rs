//! Minimap + Objective Markers HUD
//!
//! `Minimap` — top-down 2D overview rendered via imgui draw lists.
//! • Shows map bounds, player blips (colour-coded per faction), and objective zones.
//! • Rotates with the local player's yaw (optional "north-up" toggle).
//! • Respects the map's `bounds_min/bounds_max` for accurate world→screen projection.
//!
//! `ObjectiveMarkerHud` — world-space → screen-space projected markers.
//! • Renders direction arrows at screen-edge when objectives are off-screen.
//! • Shows distance and faction ownership label.
//!
//! Both widgets integrate with `Hud` via `Hud::minimap` and `Hud::objective_markers`.

use crate::ui::style::*;
use crate::ui::overlay_window;
use glam::{Mat4, Vec2, Vec3, Vec4};
use imgui::{ImColor32, Ui};

// ─── Types shared with game ───────────────────────────────────────────────────

/// Faction colour table (RGBA u8).
fn faction_color(faction: &str) -> ImColor32 {
    match faction {
        "Stormguard" => ImColor32::from_rgba(255, 140, 30, 220),
        "Ironclad" => ImColor32::from_rgba(80, 180, 255, 220),
        "Shadowtech" => ImColor32::from_rgba(160, 60, 220, 220),
        "TheLattice" => ImColor32::from_rgba(60, 220, 120, 220),
        _ => ImColor32::from_rgba(200, 200, 200, 180),
    }
}

// ─── Player blip ─────────────────────────────────────────────────────────────

/// One entity shown on the minimap.
#[derive(Debug, Clone)]
pub struct MinimapBlip {
    pub entity_id: u32,
    pub position: Vec3,
    /// Yaw in radians (for directional arrow on blip).
    pub yaw_rad: f32,
    pub faction: String,
    pub is_local: bool,
    pub alive: bool,
}

// ─── Objective marker ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveKind {
    ControlPoint,
    Flag,
    Base,
    Hazard,
}

/// One world-space objective for HUD markers.
#[derive(Debug, Clone)]
pub struct ObjectiveMarker {
    pub id: u32,
    pub position: Vec3,
    pub kind: ObjectiveKind,
    pub label: String,
    pub owner: Option<String>, // faction name or None = neutral
    pub captured: f32,         // 0.0..1.0 capture progress
}

impl ObjectiveMarker {
    fn color(&self) -> ImColor32 {
        ImColor32::from_rgba(
            (BRIGHT_CYAN[0] * 255.0) as u8,
            (BRIGHT_CYAN[1] * 255.0) as u8,
            (BRIGHT_CYAN[2] * 255.0) as u8,
            200,
        )
    }

    fn icon(&self) -> &'static str {
        match self.kind {
            ObjectiveKind::ControlPoint => "[CP]",
            ObjectiveKind::Flag => "[F]",
            ObjectiveKind::Base => "[B]",
            ObjectiveKind::Hazard => "[!]",
        }
    }
}

// ─── Minimap ──────────────────────────────────────────────────────────────────

pub struct Minimap {
    /// Screen position of the minimap panel (top-left corner).
    pub pos: [f32; 2],
    /// Size of the minimap square in screen pixels.
    pub size: f32,
    /// World-space bounds of the current map.
    pub world_min: Vec3,
    pub world_max: Vec3,
    /// Whether the map rotates with the local player's yaw.
    pub rotate: bool,
    /// Local player's current yaw (radians) for rotation mode.
    pub local_yaw: f32,
    /// Zoom factor (1.0 = full map, 2.0 = 2× zoom centred on player).
    pub zoom: f32,
    /// Local player position (minimap centre when zoom > 1).
    pub local_pos: Vec3,

    pub blips: Vec<MinimapBlip>,
    pub objectives: Vec<ObjectiveMarker>,
    pub visible: bool,
}

impl Default for Minimap {
    fn default() -> Self {
        Self {
            pos: [16.0, 16.0],
            size: 200.0,
            world_min: Vec3::new(-80.0, -20.0, -80.0),
            world_max: Vec3::new(80.0, 30.0, 80.0),
            rotate: false,
            local_yaw: 0.0,
            zoom: 1.0,
            local_pos: Vec3::ZERO,
            blips: Vec::new(),
            objectives: Vec::new(),
            visible: true,
        }
    }
}

impl Minimap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Update blips and objectives from the current game state.
    pub fn update(
        &mut self,
        blips: Vec<MinimapBlip>,
        objectives: Vec<ObjectiveMarker>,
        local_pos: Vec3,
        local_yaw: f32,
    ) {
        self.blips = blips;
        self.objectives = objectives;
        self.local_pos = local_pos;
        self.local_yaw = local_yaw;
    }

    /// Set map bounds from the active `MapDef`.
    pub fn set_bounds(&mut self, min: Vec3, max: Vec3) {
        self.world_min = min;
        self.world_max = max;
    }

    // ── Coordinate conversion ─────────────────────────────────────────────────

    /// World XZ → minimap screen position (pixels from panel origin).
    fn world_to_screen(&self, world_xz: Vec2) -> Vec2 {
        let span_x = self.world_max.x - self.world_min.x;
        let span_z = self.world_max.z - self.world_min.z;

        // Centre when zoomed.
        let origin = if self.zoom > 1.0 + 1e-3 {
            Vec2::new(self.local_pos.x, self.local_pos.z)
        } else {
            Vec2::new(
                self.world_min.x + span_x * 0.5,
                self.world_min.z + span_z * 0.5,
            )
        };

        let mut rel = (world_xz - origin) * self.zoom;

        // Optional rotation (rotate map so local player faces up).
        if self.rotate {
            let (sin, cos) = (-self.local_yaw).sin_cos();
            rel = Vec2::new(rel.x * cos - rel.y * sin, rel.x * sin + rel.y * cos);
        }

        // Map to [0..size].
        let half = self.size * 0.5;
        let px = half + rel.x / span_x * self.size * self.zoom;
        let pz = half - rel.y / span_z * self.size * self.zoom; // Z flipped (screen Y)
        Vec2::new(px, pz)
    }

    /// Clamp a screen-space point to the minimap border.
    fn clamp_to_border(&self, p: Vec2) -> Vec2 {
        Vec2::new(
            p.x.clamp(2.0, self.size - 2.0),
            p.y.clamp(2.0, self.size - 2.0),
        )
    }

    fn is_in_minimap(&self, p: Vec2) -> bool {
        p.x >= 0.0 && p.x <= self.size && p.y >= 0.0 && p.y <= self.size
    }

    // ── Render ────────────────────────────────────────────────────────────────

    pub fn render(&self, ui: &Ui) {
        if !self.visible {
            return;
        }

        let [ox, oy] = self.pos;
        let sz = self.size;

        overlay_window(ui, "##minimap", [ox, oy], [sz + 4.0, sz + 4.0], 0.65, || {
            let draw = ui.get_window_draw_list();
            let screen = ui.cursor_screen_pos();
            let [sx, sy] = screen;

            // Map background
            draw.add_rect(
                [sx, sy],
                [sx + sz, sy + sz],
                ImColor32::from_rgba(
                    (DEEP_TEAL[0] * 255.0) as u8,
                    (DEEP_TEAL[1] * 255.0) as u8,
                    (DEEP_TEAL[2] * 255.0) as u8,
                    200,
                ),
            )
            .filled(true)
            .build();

            // Map border
            draw.add_rect(
                [sx, sy],
                [sx + sz, sy + sz],
                ImColor32::from_rgba(80, 90, 110, 200),
            )
            .build();

            // ── Objective zones ──────────────────────────────────────────────────
            for obj in &self.objectives {
                let wp = Vec2::new(obj.position.x, obj.position.z);
                let sp = self.world_to_screen(wp);
                if !self.is_in_minimap(sp) {
                    continue;
                }

                let col = obj.color();
                let cx = sx + sp.x;
                let cy = sy + sp.y;
                let r = 6.0_f32;

                match obj.kind {
                    ObjectiveKind::ControlPoint | ObjectiveKind::Base => {
                        draw.add_circle([cx, cy], r, col).filled(true).build();
                        // Capture progress ring
                        if obj.captured > 0.0 && obj.captured < 1.0 {
                            let arc_col = ImColor32::from_rgba(255, 255, 80, 200);
                            draw.add_circle([cx, cy], r + 3.0, arc_col)
                                .num_segments(16)
                                .build();
                        }
                    }
                    ObjectiveKind::Flag => {
                        // Diamond shape
                        draw.add_triangle([cx, cy - r], [cx + r, cy], [cx - r, cy], col)
                            .filled(true)
                            .build();
                    }
                    ObjectiveKind::Hazard => {
                        // ! marker
                        let warn = ImColor32::from_rgba(255, 60, 40, 200);
                        draw.add_rect([cx - 3.0, cy - r], [cx + 3.0, cy + r], warn)
                            .filled(true)
                            .build();
                    }
                }

                // Label
                let lx = cx + 8.0;
                let ly = cy - 6.0;
                draw.add_text([lx, ly], col, &obj.label);
            }

            // ── Player blips ─────────────────────────────────────────────────────
            for blip in &self.blips {
                if !blip.alive {
                    continue;
                }

                let wp = Vec2::new(blip.position.x, blip.position.z);
                let sp = self.world_to_screen(wp);
                let col = if blip.is_local {
                    ImColor32::from_rgba(
                        (VIVID_ORANGE[0] * 255.0) as u8,
                        (VIVID_ORANGE[1] * 255.0) as u8,
                        (VIVID_ORANGE[2] * 255.0) as u8,
                        240,
                    )
                } else {
                    faction_color(&blip.faction)
                };

                let cx = sx + sp.x;
                let cy = sy + sp.y;

                if self.is_in_minimap(sp) {
                    let r = if blip.is_local { 5.0 } else { 3.5 };
                    draw.add_circle([cx, cy], r, col).filled(true).build();

                    // Directional arrow for local player
                    if blip.is_local {
                        let yaw = if self.rotate { 0.0 } else { blip.yaw_rad };
                        let (sin, cos) = yaw.sin_cos();
                        let tip = [cx + sin * 9.0, cy - cos * 9.0];
                        let left = [cx + cos * 4.0, cy + sin * 4.0];
                        let right = [cx - cos * 4.0, cy - sin * 4.0];
                        draw.add_triangle(
                            tip,
                            left,
                            right,
                            ImColor32::from_rgba(255, 255, 255, 240),
                        )
                        .filled(true)
                        .build();
                    }
                } else {
                    // Off-map: draw edge arrow
                    let clamped = self.clamp_to_border(sp);
                    let ecx = sx + clamped.x;
                    let ecy = sy + clamped.y;
                    draw.add_triangle(
                        [ecx, ecy - 5.0],
                        [ecx - 4.0, ecy + 4.0],
                        [ecx + 4.0, ecy + 4.0],
                        col,
                    )
                    .filled(true)
                    .build();
                }
            }
        });
    }
}

// ─── ObjectiveMarkerHud ───────────────────────────────────────────────────────


/// Projects objective world positions to screen and draws markers.
/// Off-screen objectives get a compass-style edge arrow + distance label.
pub struct ObjectiveMarkerHud {
    pub markers: Vec<ObjectiveMarker>,
    pub visible: bool,
    /// Camera field of view (vertical, radians) — for depth culling.
    pub fov_y: f32,
    /// Margin from screen edge for off-screen arrows (pixels).
    pub margin: f32,
}

impl Default for ObjectiveMarkerHud {
    fn default() -> Self {
        Self {
            markers: Vec::new(),
            visible: true,
            fov_y: std::f32::consts::FRAC_PI_3,
            margin: 32.0,
        }
    }
}

impl ObjectiveMarkerHud {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, markers: Vec<ObjectiveMarker>) {
        self.markers = markers;
    }

    pub fn render(&self, ui: &Ui, view_proj: &Mat4, camera_pos: Vec3, display_size: [f32; 2]) {
        if !self.visible {
            return;
        }

        let [sw, sh] = display_size;
        let draw = ui.get_background_draw_list();

        for marker in &self.markers {
            let world = marker.position;
            let to_obj = world - camera_pos;
            let dist = to_obj.length();
            let col = ImColor32::from_rgba(
                (BRIGHT_CYAN[0] * 255.0) as u8,
                (BRIGHT_CYAN[1] * 255.0) as u8,
                (BRIGHT_CYAN[2] * 255.0) as u8,
                200,
            );

            // Project to NDC.
            let clip = *view_proj * Vec4::new(world.x, world.y, world.z, 1.0);
            let in_front = clip.w > 0.0;
            let ndc_x = clip.x / clip.w;
            let ndc_y = clip.y / clip.w;

            let screen_x = (ndc_x * 0.5 + 0.5) * sw;
            let screen_y = (-ndc_y * 0.5 + 0.5) * sh;

            let on_screen = in_front && ndc_x.abs() <= 1.0 && ndc_y.abs() <= 1.0;

            if on_screen {
                // ── On-screen marker ─────────────────────────────────────────
                let label = format!("{} {} {:.0}m", marker.icon(), marker.label, dist);
                let [tw, _] = ui.calc_text_size(&label);

                // Icon circle
                draw.add_circle([screen_x, screen_y - 20.0], 10.0, col)
                    .filled(true)
                    .build();

                // Label background
                let tx = screen_x - tw * 0.5;
                let ty = screen_y - 38.0;
                draw.add_rect(
                    [tx - 4.0, ty - 2.0],
                    [tx + tw + 4.0, ty + 16.0],
                    ImColor32::from_rgba(0, 0, 0, 160),
                )
                .filled(true)
                .build();

                draw.add_text([tx, ty], col, &label);

                // Capture bar if in progress
                if marker.kind == ObjectiveKind::ControlPoint {
                    let bar_w = 60.0f32;
                    let bx = screen_x - bar_w * 0.5;
                    let by = screen_y + 2.0;
                    draw.add_rect(
                        [bx, by],
                        [bx + bar_w, by + 5.0],
                        ImColor32::from_rgba(50, 50, 50, 180),
                    )
                    .filled(true)
                    .build();
                    draw.add_rect([bx, by], [bx + bar_w * marker.captured, by + 5.0], col)
                        .filled(true)
                        .build();
                }
            } else if in_front || dist > 5.0 {
                // ── Off-screen arrow ─────────────────────────────────────────
                // Direction from screen centre toward projected position.
                let cx = sw * 0.5;
                let cy = sh * 0.5;

                let dir_x = if in_front {
                    screen_x - cx
                } else {
                    -(screen_x - cx)
                };
                let dir_y = if in_front {
                    screen_y - cy
                } else {
                    -(screen_y - cy)
                };
                let len = (dir_x * dir_x + dir_y * dir_y).sqrt().max(1e-5);
                let nx = dir_x / len;
                let ny = dir_y / len;

                // Clamp to screen edge with margin.
                let m = self.margin;
                let max_x = sw * 0.5 - m;
                let max_y = sh * 0.5 - m;
                let scale = (max_x / nx.abs()).min(max_y / ny.abs()).abs();
                let ex = cx + nx * scale;
                let ey = cy + ny * scale;

                // Arrow triangle.
                let size = 12.0f32;
                let perp_x = -ny * size * 0.5;
                let perp_y = nx * size * 0.5;
                draw.add_triangle(
                    [ex + nx * size, ey + ny * size],
                    [ex + perp_x, ey + perp_y],
                    [ex - perp_x, ey - perp_y],
                    col,
                )
                .filled(true)
                .build();

                // Distance label near arrow.
                let dist_label = format!("{:.0}m", dist);
                draw.add_text(
                    [ex + nx * size + 4.0, ey + ny * size - 6.0],
                    col,
                    &dist_label,
                );
            }
        }
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_minimap() -> Minimap {
        let mut m = Minimap::new();
        m.world_min = Vec3::new(-80.0, 0.0, -80.0);
        m.world_max = Vec3::new(80.0, 0.0, 80.0);
        m
    }

    #[test]
    fn world_to_screen_centre() {
        let m = make_minimap();
        let sp = m.world_to_screen(Vec2::ZERO);
        let half = m.size * 0.5;
        assert!((sp.x - half).abs() < 1.0, "centre X: {}", sp.x);
        assert!((sp.y - half).abs() < 1.0, "centre Y: {}", sp.y);
    }

    #[test]
    fn world_to_screen_corner() {
        let m = make_minimap();
        // World (-80, -80) should map to (0, size) — top-left world = bottom-left screen
        let sp = m.world_to_screen(Vec2::new(-80.0, -80.0));
        assert!(sp.x < 1.0, "X at left edge: {}", sp.x);
        assert!(sp.y > m.size - 1.0, "Y at bottom edge: {}", sp.y);
    }

    #[test]
    fn zoom_doubles_scale() {
        let mut m = make_minimap();
        let base = m.world_to_screen(Vec2::new(40.0, 0.0));
        m.zoom = 2.0;
        let zoomed = m.world_to_screen(Vec2::new(40.0, 0.0));
        // At zoom=2 the point should be further from centre.
        let base_d = (base.x - m.size * 0.5).abs();
        let zoomed_d = (zoomed.x - m.size * 0.5).abs();
        assert!(zoomed_d > base_d, "zoom should increase apparent distance");
    }

    #[test]
    fn is_in_minimap_border_points() {
        let m = make_minimap();
        assert!(m.is_in_minimap(Vec2::new(100.0, 100.0)));
        assert!(!m.is_in_minimap(Vec2::new(-1.0, 100.0)));
        assert!(!m.is_in_minimap(Vec2::new(100.0, m.size + 1.0)));
    }

    #[test]
    fn objective_icon_mapping() {
        assert_eq!(
            ObjectiveMarker {
                id: 0,
                position: Vec3::ZERO,
                kind: ObjectiveKind::Flag,
                label: String::new(),
                owner: None,
                captured: 0.0
            }
            .icon(),
            "[F]"
        );
        assert_eq!(
            ObjectiveMarker {
                id: 0,
                position: Vec3::ZERO,
                kind: ObjectiveKind::ControlPoint,
                label: String::new(),
                owner: None,
                captured: 0.0
            }
            .icon(),
            "[CP]"
        );
    }

    #[test]
    fn clamp_to_border_clamps() {
        let m = make_minimap();
        let sp = m.clamp_to_border(Vec2::new(-100.0, 500.0));
        assert!(sp.x >= 2.0 && sp.x <= m.size - 2.0);
        assert!(sp.y >= 2.0 && sp.y <= m.size - 2.0);
    }
}
