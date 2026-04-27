-- Lua scripting for game modes (called from Rust via mlua)
local GameMode = {}

function GameMode.on_round_start(mode_name, faction_count)
    print("Round started: " .. mode_name .. " with " .. faction_count .. " factions")
    -- asymmetric balance hook
    if mode_name == "CaptureTheFlag" then
        -- Lua can override spawn weights
        return { stormguard_weight = 1.2, ironclad_weight = 0.9 }
    end
    return {}
end

function GameMode.on_flag_captured(player_id, flag_team)
    -- custom PvP logic
    return true -- continue default handling
end

return GameMode
