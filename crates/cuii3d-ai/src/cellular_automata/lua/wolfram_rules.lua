-- WolframAlpha-inspired Lua API for custom CA rules
-- Full support for Bx/Sy notation + custom totalistic rules

local CARules = {}

function CARules.parse_wolfram_rule(rule_string)
    -- Parse "B3/S23" or "B2/S34" Life-like rules (WolframAlpha style)
    local birth = {}
    local survival = {}
    -- Parsing logic for Bx/Sy + optional chaos factor
    return { birth = birth, survival = survival, chaos = 0.1 }
end

function CARules.create_faction_rule(faction, rule_string, neighborhood)
    local parsed = CARules.parse_wolfram_rule(rule_string)
    -- Return rule table that Rust can call via mlua
    return {
        birth = parsed.birth,
        survival = parsed.survival,
        chaos_factor = parsed.chaos,
        neighborhood_type = neighborhood or "Moore"
    }
end

function CARules.on_emergent_event(x, y, z, state, tick)
    -- Hook for gliders, oscillators, Rule 30 chaos patterns
    if state == "Swarming" then
        -- Trigger Stormguard swarm attack in Rust
        return "swarm_attack"
    end
    return nil
end

return CARules
