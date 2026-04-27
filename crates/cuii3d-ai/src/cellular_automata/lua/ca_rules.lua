-- Lua script for custom CA rules per faction / mode
-- Called from Rust via mlua on game start and mode change

local CARules = {}

function CARules.get_rules(faction_name, mode_name)
    if faction_name == "Stormguard" then
        return {
            birth_min = 2,
            birth_max = 4,
            survival_min = 3,
            survival_max = 5,
            infection_chance = 0.08,
            swarm_radius = 15.0,
            description = "High mobility swarm formation"
        }
    elseif faction_name == "Ironclad" then
        return {
            birth_min = 3,
            birth_max = 3,
            survival_min = 2,
            survival_max = 6,
            infection_chance = 0.02,
            swarm_radius = 8.0,
            description = "Tanky defensive clusters"
        }
    elseif faction_name == "Shadowtech" then
        return {
            birth_min = 1,
            birth_max = 5,
            survival_min = 1,
            survival_max = 3,
            infection_chance = 0.35,
            swarm_radius = 10.0,
            description = "Stealthy infected spread"
        }
    end
    return { birth_min = 3, birth_max = 3, survival_min = 2, survival_max = 3, infection_chance = 0.1, swarm_radius = 10.0 }
end

function CARules.on_cell_birth(x, y, z, faction)
    -- Custom Lua hook for special effects (spawn particles, sounds)
    return true
end

return CARules
