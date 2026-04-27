-- Lua for The Lattice alien visual / behavior hooks (mysterious crystalline contrast)
local Lattice = {}

function Lattice.on_pattern_emerge(x, y, z, pattern_type)
    if pattern_type == "glider" then
        -- Trigger fast-moving alien projectile swarm
        return { speed = 45.0, damage = 85.0, alien_glow = true }
    elseif pattern_type == "oscillator" then
        -- Pulsing shield / overpowered area denial
        return { pulse_rate = 0.4, radius = 22.0 }
    end
    return nil
end

function Lattice.get_alien_contrast_shader()
    return "crystalline_lattice_glow" -- hard visual contrast to human factions
end

return Lattice
