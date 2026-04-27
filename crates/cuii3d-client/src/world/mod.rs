//! World systems — terrain, destructibles, doors, vehicles, foliage, wind, biome, atmosphere, wildlife.

pub use cuii3d_world::deformable_terrain::{
    DeformBudget, DeformCommand, DeformLayer, DeformLayerManager, DeformationType,
    DEFORM_LAYER_PRIMITIVE_LIMIT, MAX_DEFORM_LAYERS,
};
pub use cuii3d_world::terrain::{TerrainChunk, TerrainConfig, TerrainLayer, TerrainManager, TerrainVertex};
pub use cuii3d_math::noise::{simplex2d, simplex3d, octaves_3d};
pub use cuii3d_world::noise::SimplexNoise;

// These are now provided by L2 crates
pub use cuii3d_world::foliage::{
    FoliageType, FoliageCluster, FoliageLayer, FoliageInstance, FoliagePlacement, InteractiveFoliage,
};
pub use cuii3d_world::wind::{
    WindSystem, WindGust, WindDeformation, WindConfig,
};
pub use cuii3d_world::biome::{
    Biome, BiomeType, BiomeRequirements, WeatherState, FactionBiomes, BiomeMap, BiomeBlend,
    BiomeBlending, BiomeChunk, BiomeGenerator, BiomalLOD, ChunkManager, WorleyConfig, WorleyNoise,
};
pub use cuii3d_world::atmosphere::{
    AtmosphericParticles, ParticleType, ParticleEmitter, WeatherSystem as AtmosphereWeatherSystem, FogSystem, AtmosphereParticleManager, FireflyBioluminescence, SeasonalParticleSystem, Season, LeafParticle, PollenGrain, LeafColor, FireflyPattern, FireflySwarmState, ParticleOverride,
};
pub use cuii3d_world::wildlife::{
    WildlifePopulation, WildlifeManager, Territory,
};
pub use cuii3d_gateway::common::{SpeciesProfile, BehaviorProfile};
pub use cuii3d_world::{AnimalCategory, TrophicLevel};

pub use cuii3d_ai::wildlife::{
    WildlifeAI, Need, CreatureState, Action,
    BirdBehavior, FlockingConfig, FlockingSystem, Boid,
    InsectType, BeeSwarm, FireflySwarm,
    WildlifeInteraction, WildlifeJournal, BehaviorType,
};
