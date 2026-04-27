// L-System generation engine for procedural plant growth
// Rust guideline compliant 2026-02-21

use cuii3d_common::Transform;
use glam::{Quat, Vec3};
use rand::prelude::*;
use rand::rngs::StdRng;

/// Stochastic L-system for plant generation with tropism support.
#[derive(Debug, Clone)]
pub struct LSystem {
    pub axiom: String,
    pub rules: std::collections::HashMap<char, String>,
    pub iterations: u32,
    pub angle: f32,
    pub length: f32,
    pub radius: f32,
    rng: StdRng,
}

/// Direction vectors for turtle graphics
const UP: Vec3 = Vec3::Y;
const FORWARD_BASE: Vec3 = Vec3::Z;

/// Result of plant generation
#[derive(Debug, Clone)]
pub struct PlantGrowth {
    pub transforms: Vec<Transform>,
    pub branches: Vec<Option<usize>>,
}

/// Tropism force type
#[derive(Debug, Clone, Copy)]
pub enum TropismType {
    Gravity,
    Light,
    Wind,
}

/// Tropism force definition
#[derive(Debug, Clone)]
pub struct Tropism {
    pub force_type: TropismType,
    pub strength: f32,
    pub direction: Vec3,
}

impl LSystem {
    pub fn new(axiom: &str, iterations: u32, angle: f32, length: f32, radius: f32) -> Self {
        let mut rules = std::collections::HashMap::new();
        rules.insert('F', "FF".to_string());
        rules.insert('X', "F-[[X]+X]+F[+FX]-X".to_string());
        rules.insert('A', "F[+A][-A]FA".to_string());

        LSystem {
            axiom: axiom.to_string(),
            rules,
            iterations,
            angle,
            length,
            radius,
            rng: StdRng::from_entropy(),
        }
    }

    pub fn add_rule(&mut self, symbol: char, expansion: &str) {
        self.rules.insert(symbol, expansion.to_string());
    }

    pub fn generate(&mut self, tropisms: &[Tropism]) -> PlantGrowth {
        let expanded = self.expand_axiom(&self.axiom);
        let mut transforms = Vec::new();
        let mut branches = Vec::new();
        let mut stack = Vec::new();
        let mut current_dir = FORWARD_BASE;
        let mut current_pos = Vec3::ZERO;

        for ch in expanded.chars() {
            match ch {
                'F' => {
                    let mut dir = current_dir;
                    let mut radius_factor = 1.0;

                    for tropism in tropisms {
                        match tropism.force_type {
                            TropismType::Gravity => {
                                 let grav = -UP * tropism.strength;
                                 dir = (dir + grav).normalize();

                            }
                            TropismType::Light => {
                                 let light = UP * tropism.strength;
                                 dir = (dir + light).normalize();

                            }
                            TropismType::Wind => {
                                let range = 2.0;
                                 let wind = Vec3::new(
                                     self.rng.gen_range(-range..range),
                                     0.0,
                                     self.rng.gen_range(-range..range),
                                 ) * tropism.strength;

                                 dir = (dir + wind).normalize();
                                 radius_factor = radius_factor * 0.8;

                            }
                        }
                    }

                    let branch_chance = self.rng.gen_range(0.0..1.0);
                    if branch_chance < 0.15 {
                        let branch_parent = transforms.len().saturating_sub(1);
                        branches.push(Some(branch_parent));
                    } else {
                        branches.push(None);
                    }

                      transforms.push(Transform {
                           position: current_pos.into(),
                           rotation: Quat::from_rotation_arc(Vec3::Z, dir).into(),
                           scale: Vec3::splat(self.radius * radius_factor).into(),
                      });


                     current_pos = current_pos + dir * self.length;

                }
                '+' => {
                    let rot_angle = self.angle.to_radians();
                    current_dir = cuii3d_math::rotate_y(current_dir, rot_angle);
                }
                 '-' => {
                     let rot_angle = (-self.angle * 1.0).to_radians();
                     current_dir = cuii3d_math::rotate_y(current_dir, rot_angle);
                 }

                '[' => {
                     stack.push(Transform {
                          position: current_pos.into(),
                          rotation: Quat::from_rotation_arc(Vec3::Z, current_dir).into(),
                          scale: Vec3::splat(self.radius).into(),
                     });

                }
                ']' => {
                     if let Some(saved) = stack.pop() {
                          current_pos = saved.position.into();
                          current_dir = Quat::from_array(saved.rotation) * Vec3::Z;
                     }

                }
                _ => {}
            }
        }

        PlantGrowth {
            transforms,
            branches,
        }
    }

    fn expand_axiom(&self, axiom: &str) -> String {
        let mut result = axiom.to_string();
        for _ in 0..self.iterations {
            let mut next = String::new();
            for ch in result.chars() {
                if let Some(expansion) = self.rules.get(&ch) {
                    next.push_str(expansion);
                } else {
                    next.push(ch);
                }
            }
            result = next;
        }
        result
    }

// Removed rotate_y function as it's now in cuii3d-math

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_l_system_generation() {
        let mut lsys = LSystem::new("F", 2, 25.0, 1.0, 0.1);
        let growth = lsys.generate(&[]);
        assert!(growth.transforms.len() > 1);
    }

    #[test]
    fn test_tropism_gravity() {
        let mut lsys = LSystem::new("F", 1, 45.0, 1.0, 0.1);
        let tropism = Tropism {
            force_type: TropismType::Gravity,
            strength: 0.5,
            direction: -UP,
        };
        let growth = lsys.generate(&[tropism]);
        assert!(growth.transforms.len() > 0);
    }

    #[test]
    fn test_branch_hierarchy() {
        let mut lsys = LSystem::new("FX", 1, 30.0, 1.0, 0.1);
        let growth = lsys.generate(&[]);
        assert_eq!(growth.branches.len(), growth.transforms.len());
    }
}
