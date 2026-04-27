-- Lattice faction crystalline asset manifest (loaded via Lua)
local LatticeAssets = {
    models = {
        glider = "assets/models/lattice/glider.glb",
        breeder = "assets/models/lattice/breeder.glb",
        oscillator = "assets/models/lattice/oscillator.glb",
    },
    textures = {
        crystal_albedo = "assets/textures/lattice/crystal_albedo.png",
        crystal_normal = "assets/textures/lattice/crystal_normal.png",
        glow_emissive = "assets/textures/lattice/glow_emissive.png",
    },
    audio = {
        emerge = "assets/audio/lattice/crystal_emerge.ogg",
        pulse = "assets/audio/lattice/pulse_hum.ogg",
    },
    particle = "assets/particles/lattice_sparkle.json"
}

return LatticeAssets
