-- Lua interface for runtime CA performance tuning (Wolfram style)
local CAPerf = {}

function CAPerf.set_performance(mode)
    if mode == "high_quality" then
        return { update_rate = 20, chunk_size = 16, parallel = true, active_culling = true }
    elseif mode == "high_performance" then
        return { update_rate = 10, chunk_size = 32, parallel = true, active_culling = true }
    elseif mode == "ultra_low" then
        return { update_rate = 5, chunk_size = 64, parallel = false, active_culling = true }
    end
    return { update_rate = 15, chunk_size = 16, parallel = true, active_culling = true }
end

function CAPerf.get_metrics()
    -- Returns string that Rust can parse for UI display
    return "CA: Active=124 | UPS=18.4 | Avg=184µs"
end

return CAPerf
