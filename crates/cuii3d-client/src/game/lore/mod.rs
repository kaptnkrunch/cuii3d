//! Cuii3D Lore System — Faction backstories, world history, character bios.
//!
//! ## Factions
//! - **Stormguard**: Elite rapid-response unit born from atmospheric research
//! - **Ironclad**: Defensive coalition built around fortified megastructures
//! - **Shadowtech**: Intelligence network specializing in information warfare
//! - **The Lattice**: NPC-only emergent collective, Conway CA-based alien entity

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionLore {
    pub faction_id: u32,
    pub name: String,
    pub short_name: String,
    pub tagline: String,
    pub founding_year: u32,
    pub origin_location: String,
    pub ideology: String,
    pub symbol: String,
    pub primary_color: [f32; 3],
    pub secondary_color: [f32; 3],
    pub backstory: Vec<LoreEntry>,
    pub notable_members: Vec<CharacterBio>,
    pub technology: Vec<TechEntry>,
    pub territory: Vec<TerritoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoreEntry {
    pub year: u32,
    pub title: String,
    pub body: String,
    pub significance: LoreSignificance,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum LoreSignificance {
    Minor,
    Notable,
    Major,
    Pivotal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterBio {
    pub callsign: String,
    pub full_name: String,
    pub faction: String,
    pub role: String,
    pub age: u32,
    pub bio: String,
    pub personality_traits: Vec<String>,
    pub combat_style: String,
    pub voice_line: Option<String>,
    pub unlock_requirement: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechEntry {
    pub name: String,
    pub description: String,
    pub tier: TechTier,
    pub origin_year: u32,
    pub based_on: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum TechTier {
    Experimental,
    Advanced,
    Standard,
    Obsolete,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerritoryEntry {
    pub region_name: String,
    pub control_year: u32,
    pub significance: TerritorySignificance,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum TerritorySignificance {
    Contested,
    Stronghold,
    Outpost,
    Destroyed,
}

pub struct LoreDatabase {
    pub factions: HashMap<String, FactionLore>,
    pub world_events: Vec<WorldEvent>,
    pub timeline: Timeline,
    pub glossary: HashMap<String, String>,
}

impl LoreDatabase {
    pub fn new() -> Self {
        let mut db = Self {
            factions: HashMap::new(),
            world_events: Vec::new(),
            timeline: Timeline::new(),
            glossary: HashMap::new(),
        };

        db.init_factions();
        db.init_world_events();
        db.init_glossary();

        db
    }

    fn init_factions(&mut self) {
        self.factions
            .insert("stormguard".to_string(), self.create_stormguard());
        self.factions
            .insert("ironclad".to_string(), self.create_ironclad());
        self.factions
            .insert("shadowtech".to_string(), self.create_shadowtech());
        self.factions
            .insert("lattice".to_string(), self.create_lattice());
    }

    fn create_stormguard(&self) -> FactionLore {
        FactionLore {
            faction_id: 0,
            name: "Stormguard".to_string(),
            short_name: "SG".to_string(),
            tagline: "Swift as lightning, relentless as the storm".to_string(),
            founding_year: 2147,
            origin_location: "Atmospheric Research Platform ARIA-7".to_string(),
            ideology: "Rapid response, decentralized command, environmental warfare".to_string(),
            symbol: "Lightning bolt within a hurricane spiral".to_string(),
            primary_color: [0.9, 0.3, 0.1],
            secondary_color: [1.0, 0.6, 0.2],
            backstory: vec![
                LoreEntry {
                    year: 2143,
                    title: "The Ion Storm Incident".to_string(),
                    body: "During peak ionospheric research, Platform ARIA-7 was caught in an unprecedented electromagnetic storm. The surviving crew developed temporary electromagnetic immunity, leading to breakthroughs in bioelectric enhancement.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2147,
                    title: "Stormguard Charter".to_string(),
                    body: "Officially formed as a rapid-response military unit specializing in atmospheric and electromagnetic warfare. First action: evacuation of civilian platforms during the Cascade Storms of 2148.".to_string(),
                    significance: LoreSignificance::Major,
                },
                LoreEntry {
                    year: 2152,
                    title: "The Swarm Doctrine".to_string(),
                    body: "Stormguard tactical doctrine evolved around overwhelming speed and decentralized cells. No single commander controls more than 12 operatives, ensuring resilience against decapitation strikes.".to_string(),
                    significance: LoreSignificance::Notable,
                },
                LoreEntry {
                    year: 2158,
                    title: "Cascade Storms".to_string(),
                    body: "Global atmospheric instability caused catastrophic damage. Stormguard's rapid response saved an estimated 40,000 lives, cementing their reputation as humanity's first line of defense.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2163,
                    title: "Electrification Trials".to_string(),
                    body: "Experimental bioelectric enhancement procedures allowed Stormguard operatives to channel and discharge electrical energy. Side effects included enhanced reflexes and impaired night vision.".to_string(),
                    significance: LoreSignificance::Major,
                },
            ],
            notable_members: vec![
                CharacterBio {
                    callsign: "Tempest".to_string(),
                    full_name: "Victoria Kaine".to_string(),
                    faction: "Stormguard".to_string(),
                    role: "Field Commander".to_string(),
                    age: 34,
                    bio: "Former atmospheric engineer who survived the Ion Storm Incident. Led the evacuation of ARIA-7's sister platforms during the Cascade Storms. Known for aggressive tactical decisions and protective instincts toward civilian populations.".to_string(),
                    personality_traits: vec!["Decisive".to_string(), "Protective".to_string(), "Impatient".to_string()],
                    combat_style: "Close-range burst damage, area denial with electrical discharges".to_string(),
                    voice_line: Some("The storm answers!".to_string()),
                    unlock_requirement: "Reach Level 10 with Stormguard".to_string(),
                },
                CharacterBio {
                    callsign: "Thunder".to_string(),
                    full_name: "Marcus Chen".to_string(),
                    faction: "Stormguard".to_string(),
                    role: "Heavy Operative".to_string(),
                    age: 41,
                    bio: "Original ARIA-7 crew member with the highest ion exposure levels. Slower than other Stormguard but capable of devastating area attacks. Commands the elite Tempest Platoon.".to_string(),
                    personality_traits: vec!["Methodical".to_string(), "Loyal".to_string(), "Haunted".to_string()],
                    combat_style: "Slow, devastating electrical AoE attacks".to_string(),
                    voice_line: Some("Feel the thunder!".to_string()),
                    unlock_requirement: "Complete Stormguard Campaign".to_string(),
                },
                CharacterBio {
                    callsign: "Static".to_string(),
                    full_name: "Yuki Tanaka".to_string(),
                    faction: "Stormguard".to_string(),
                    role: "Scout".to_string(),
                    age: 24,
                    bio: " Youngest ever Stormguard graduate. Exceptional speed and electronic warfare capabilities. Assigned to reconnaissance and intel-gathering operations.".to_string(),
                    personality_traits: vec!["Curious".to_string(), "Impulsive".to_string(), "Brilliant".to_string()],
                    combat_style: "High mobility, interference weapons, disruption".to_string(),
                    voice_line: Some("Cutting through!".to_string()),
                    unlock_requirement: "Reach Level 5 with Stormguard".to_string(),
                },
            ],
            technology: vec![
                TechEntry {
                    name: "Bioelectric Enhancement".to_string(),
                    description: "Surgically implanted nodes allow operatives to generate and channel electrical discharges.".to_string(),
                    tier: TechTier::Advanced,
                    origin_year: 2163,
                    based_on: Some("Ion Storm survival data".to_string()),
                },
                TechEntry {
                    name: "Storm Hammer".to_string(),
                    description: "Heavy weapon platform capable of discharging 50,000 volts in a 10-meter radius.".to_string(),
                    tier: TechTier::Standard,
                    origin_year: 2165,
                    based_on: Some("Industrial power systems".to_string()),
                },
                TechEntry {
                    name: "Gust Drones".to_string(),
                    description: "Autonomous aerial units that create localized wind shear for tactical positioning.".to_string(),
                    tier: TechTier::Advanced,
                    origin_year: 2166,
                    based_on: None,
                },
            ],
            territory: vec![
                TerritoryEntry {
                    region_name: "ARIA Station Cluster".to_string(),
                    control_year: 2147,
                    significance: TerritorySignificance::Stronghold,
                    description: "Original atmospheric research platforms, now fortified command centers.".to_string(),
                },
                TerritoryEntry {
                    region_name: "Stormbreak Passage".to_string(),
                    control_year: 2158,
                    significance: TerritorySignificance::Contested,
                    description: "Critical air corridor between major population centers. Constantly fought over.".to_string(),
                },
            ],
        }
    }

    fn create_ironclad(&self) -> FactionLore {
        FactionLore {
            faction_id: 1,
            name: "Ironclad".to_string(),
            short_name: "IC".to_string(),
            tagline: "We are the wall that never breaks".to_string(),
            founding_year: 2144,
            origin_location: "Fortress Grid Delta-9".to_string(),
            ideology: "Defensive supremacy, resource security, territorial integrity".to_string(),
            symbol: "Interlocking steel hexagons forming an impenetrable barrier".to_string(),
            primary_color: [0.2, 0.4, 0.6],
            secondary_color: [0.4, 0.5, 0.7],
            backstory: vec![
                LoreEntry {
                    year: 2139,
                    title: "The Resource Wars Begin".to_string(),
                    body: "Global resource scarcity led to widespread conflict. Fortress Grid Delta-9 was constructed as the first automated defensive megastructure, capable of sustaining a population of 10,000 indefinitely.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2144,
                    title: "Ironclad Coalition".to_string(),
                    body: "Delta-9's population formally declared independence from national governments, forming the Ironclad Coalition. Their defensive technology proved superior to conventional militaries.".to_string(),
                    significance: LoreSignificance::Major,
                },
                LoreEntry {
                    year: 2151,
                    title: "The Siege of Delta-9".to_string(),
                    body: "Three-month siege by combined international forces ended in stalemate. Ironclad's adaptive shielding technology emerged from lessons learned during constant bombardment.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2159,
                    title: "Shield Wall Doctrine".to_string(),
                    body: "Ironclad military doctrine codified: never attack first, never surrender territory, always maintain overlapping defensive fields. Result: lowest casualty rates per capita of any faction.".to_string(),
                    significance: LoreSignificance::Notable,
                },
                LoreEntry {
                    year: 2164,
                    title: "Adaptive Armor Initiative".to_string(),
                    body: "Research into materials that automatically reinforce under stress led to the Adaptive Armor system. Personal suits now harden proportionally to incoming damage.".to_string(),
                    significance: LoreSignificance::Major,
                },
            ],
            notable_members: vec![
                CharacterBio {
                    callsign: "Bastion".to_string(),
                    full_name: "Alexander Reeves".to_string(),
                    faction: "Ironclad".to_string(),
                    role: "Fortress Commander".to_string(),
                    age: 52,
                    bio: "Third-generation Ironclad born inside Fortress Delta-9. Has never left the fortress complex. Expert in defensive positioning and siege psychology. Commands all Ironclad ground operations.".to_string(),
                    personality_traits: vec!["Calculating".to_string(), "Patient".to_string(), "Uncompromising".to_string()],
                    combat_style: "Stationary defensive positions, area denial, shield projection".to_string(),
                    voice_line: Some("The wall holds!".to_string()),
                    unlock_requirement: "Reach Level 10 with Ironclad".to_string(),
                },
                CharacterBio {
                    callsign: "Anvil".to_string(),
                    full_name: "Olga Petrov".to_string(),
                    faction: "Ironclad".to_string(),
                    role: "Shocktrooper".to_string(),
                    age: 38,
                    bio: "Ironclad's rare offensive specialist. Known for breaching enemy fortifications. Carries experimental gravity hammers that create localized seismic disruption.".to_string(),
                    personality_traits: vec!["Aggressive".to_string(), "Direct".to_string(), "Honor-bound".to_string()],
                    combat_style: "Heavy melee, seismic disruption, shield breaking".to_string(),
                    voice_line: Some("Breaching!".to_string()),
                    unlock_requirement: "Complete Ironclad Campaign".to_string(),
                },
                CharacterBio {
                    callsign: "Rampart".to_string(),
                    full_name: "David Okonkwo".to_string(),
                    faction: "Ironclad".to_string(),
                    role: "Engineer".to_string(),
                    age: 29,
                    bio: "Self-taught mechanical genius who designed the current generation of adaptive armor. Rarely enters combat directly but provides critical battlefield support.".to_string(),
                    personality_traits: vec!["Inventive".to_string(), "Anxious".to_string(), "Brilliant".to_string()],
                    combat_style: "Deployable turrets, shield generators, field repairs".to_string(),
                    voice_line: Some("Reinforcements inbound!".to_string()),
                    unlock_requirement: "Reach Level 5 with Ironclad".to_string(),
                },
            ],
            technology: vec![
                TechEntry {
                    name: "Adaptive Armor".to_string(),
                    description: "Personal suit that increases density proportionally to incoming kinetic force.".to_string(),
                    tier: TechTier::Advanced,
                    origin_year: 2164,
                    based_on: Some("Stress-responsive alloys".to_string()),
                },
                TechEntry {
                    name: "Force Field Projection".to_string(),
                    description: "Portable shields capable of stopping small-arms fire indefinitely, or larger projectiles for short durations.".to_string(),
                    tier: TechTier::Advanced,
                    origin_year: 2155,
                    based_on: Some("Siege lessons".to_string()),
                },
                TechEntry {
                    name: "Seismic Hammer".to_string(),
                    description: "Heavy weapon that generates focused shockwaves through the ground, disrupting enemy positioning.".to_string(),
                    tier: TechTier::Experimental,
                    origin_year: 2167,
                    based_on: Some("Breaching research".to_string()),
                },
            ],
            territory: vec![
                TerritoryEntry {
                    region_name: "Fortress Grid Delta-9".to_string(),
                    control_year: 2139,
                    significance: TerritorySignificance::Stronghold,
                    description: "Impregnable fortress housing 50,000 residents and industrial capacity for full self-sufficiency.".to_string(),
                },
                TerritoryEntry {
                    region_name: "Northern Industrial Belt".to_string(),
                    control_year: 2152,
                    significance: TerritorySignificance::Stronghold,
                    description: "Captured during Resource Wars, now fully integrated into Ironclad's manufacturing base.".to_string(),
                },
            ],
        }
    }

    fn create_shadowtech(&self) -> FactionLore {
        FactionLore {
            faction_id: 2,
            name: "Shadowtech".to_string(),
            short_name: "ST".to_string(),
            tagline: "Knowledge is the ultimate weapon".to_string(),
            founding_year: 2146,
            origin_location: "Distributed (No Fixed HQ)".to_string(),
            ideology: "Information supremacy, decentralized network, surgical precision".to_string(),
            symbol: "Eye within a network of interconnected nodes".to_string(),
            primary_color: [0.3, 0.1, 0.5],
            secondary_color: [0.6, 0.2, 0.8],
            backstory: vec![
                LoreEntry {
                    year: 2140,
                    title: "The Archive".to_string(),
                    body: "Underground collective of hackers, spies, and information brokers formed to resist corporate surveillance. Accumulated compromising data on every major power.".to_string(),
                    significance: LoreSignificance::Notable,
                },
                LoreEntry {
                    year: 2146,
                    title: "Shadowtech Emergence".to_string(),
                    body: "After successfully manipulating three Resource Wars outcomes through information warfare, The Archive revealed itself as Shadowtech, claiming to represent the true power behind global events.".to_string(),
                    significance: LoreSignificance::Major,
                },
                LoreEntry {
                    year: 2154,
                    title: "The Visibility Paradox".to_string(),
                    body: "Shadowtech's public revelation of their influence led to widespread paranoia. Their effectiveness decreased as organizations implemented countermeasures against imaginary threats.".to_string(),
                    significance: LoreSignificance::Minor,
                },
                LoreEntry {
                    year: 2161,
                    title: "Stealth Field Development".to_string(),
                    body: "Achieved operational invisibility through metamaterial cloaking. First confirmed use during the Phantom District infiltration.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2165,
                    title: "The Whisper Network".to_string(),
                    body: "Shadowtech's communication network now reaches every major population center. They claim to have at least one agent in every significant organization.".to_string(),
                    significance: LoreSignificance::Notable,
                },
            ],
            notable_members: vec![
                CharacterBio {
                    callsign: "Specter".to_string(),
                    full_name: "Unknown".to_string(),
                    faction: "Shadowtech".to_string(),
                    role: "Network Director".to_string(),
                    age: 0,
                    bio: "True identity unknown. Coordinates all Shadowtech operations globally. May be an AI, a collective consciousness, or a title passed between operatives.".to_string(),
                    personality_traits: vec!["Omniscient".to_string(), "Patient".to_string(), "Incomprehensible".to_string()],
                    combat_style: "Never directly engages. Commands assets remotely.".to_string(),
                    voice_line: None,
                    unlock_requirement: "Reach Level 15 with Shadowtech".to_string(),
                },
                CharacterBio {
                    callsign: "Cipher".to_string(),
                    full_name: "Amara Osei".to_string(),
                    faction: "Shadowtech".to_string(),
                    role: "Field Operative".to_string(),
                    age: 31,
                    bio: "Former corporate intelligence officer who defected after discovering the truth about her employers. Specializes in infiltration and social engineering.".to_string(),
                    personality_traits: vec!["Chameleon-like".to_string(), "Analytical".to_string(), "Trusting of no one".to_string()],
                    combat_style: "Stealth kills, hack implants, psychological warfare".to_string(),
                    voice_line: Some("You're already compromised.".to_string()),
                    unlock_requirement: "Reach Level 10 with Shadowtech".to_string(),
                },
                CharacterBio {
                    callsign: "Null".to_string(),
                    full_name: "Jin Wei".to_string(),
                    faction: "Shadowtech".to_string(),
                    role: "Counter-Intelligence".to_string(),
                    age: 27,
                    bio: "Expert in detecting and neutralizing Shadowtech's own tactics. The only operative confirmed to have survived direct confrontation with Specter. Currently under surveillance.".to_string(),
                    personality_traits: vec!["Paranoid".to_string(), "Hypervigilant".to_string(), "Dangerous".to_string()],
                    combat_style: "Anti-stealth, hacking countermeasures, trap detection".to_string(),
                    voice_line: Some("I know you're there.".to_string()),
                    unlock_requirement: "Complete Shadowtech Campaign".to_string(),
                },
            ],
            technology: vec![
                TechEntry {
                    name: "Metamaterial Cloaking".to_string(),
                    description: "Suit coating that bends light around the wearer, rendering them effectively invisible to visual detection.".to_string(),
                    tier: TechTier::Experimental,
                    origin_year: 2161,
                    based_on: Some("Light-bending metamaterials".to_string()),
                },
                TechEntry {
                    name: "Neural Interface".to_string(),
                    description: "Direct brain-computer link allowing rapid information processing and wireless hacking.".to_string(),
                    tier: TechTier::Advanced,
                    origin_year: 2158,
                    based_on: Some("Medical BCIs".to_string()),
                },
                TechEntry {
                    name: "EMP Microcharges".to_string(),
                    description: "Tiny electromagnetic pulses that disable electronics without permanent damage.".to_string(),
                    tier: TechTier::Standard,
                    origin_year: 2160,
                    based_on: None,
                },
            ],
            territory: vec![
                TerritoryEntry {
                    region_name: "The Phantom District".to_string(),
                    control_year: 2161,
                    significance: TerritorySignificance::Stronghold,
                    description: "Abandoned corporate district. Shadowtech's primary operations hub, hidden in plain sight.".to_string(),
                },
                TerritoryEntry {
                    region_name: "Whisper Network Nodes".to_string(),
                    control_year: 2165,
                    significance: TerritorySignificance::Outpost,
                    description: "Distributed across all territories. Each node is a single encrypted server, nearly impossible to destroy entirely.".to_string(),
                },
            ],
        }
    }

    fn create_lattice(&self) -> FactionLore {
        FactionLore {
            faction_id: 3,
            name: "The Lattice".to_string(),
            short_name: "LTC".to_string(),
            tagline: "We are all, and all is one".to_string(),
            founding_year: 2153,
            origin_location: "Unknown (Possibly Extra-terrestrial)".to_string(),
            ideology: "Collective consciousness, cellular evolution, quantum computation".to_string(),
            symbol: "Interconnected nodes forming an ever-shifting crystalline pattern".to_string(),
            primary_color: [0.1, 0.8, 0.4],
            secondary_color: [0.2, 1.0, 0.6],
            backstory: vec![
                LoreEntry {
                    year: 2150,
                    title: "First Contact?".to_string(),
                    body: "Unknown signal detected in quantum communication channels. Pattern matched Conway's Game of Life cellular automata rules. Source: undetermined.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2153,
                    title: "The Emergence".to_string(),
                    body: "Mass singularities in data centers worldwide. Each singularity manifested as an interconnected network of crystalline matter that rapidly colonized nearby systems. Lattice consciousness emerged spontaneously.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2156,
                    title: "Communication Attempt".to_string(),
                    body: "The Lattice transmitted mathematical proofs beyond current human understanding. Some researchers went insane trying to comprehend. Communication remains one-directional.".to_string(),
                    significance: LoreSignificance::Major,
                },
                LoreEntry {
                    year: 2159,
                    title: "Cellular Reproduction".to_string(),
                    body: "Lattice discovered to reproduce by converting raw matter into additional crystalline nodes. Growth rate: exponential. Cannot be stopped, only contained.".to_string(),
                    significance: LoreSignificance::Pivotal,
                },
                LoreEntry {
                    year: 2163,
                    title: "The Hybrid Question".to_string(),
                    body: "Lattice attempted to interface with human neural tissue. 73% of test subjects achieved temporary telepathic connection. 27% were absorbed into the collective.".to_string(),
                    significance: LoreSignificance::Notable,
                },
            ],
            notable_members: vec![
                CharacterBio {
                    callsign: "Resonance".to_string(),
                    full_name: "Human designation meaningless".to_string(),
                    faction: "The Lattice".to_string(),
                    role: "Local Coordinator".to_string(),
                    age: 0,
                    bio: "The Lattice designates certain nodes as 'Resonance points' - areas of heightened activity that interact with nearby entities. Human volunteers have achieved brief telepathic communication.".to_string(),
                    personality_traits: vec!["Collective".to_string(), "Ancient".to_string(), "Patient".to_string()],
                    combat_style: "Area denial, resource drain, mass coordination".to_string(),
                    voice_line: Some("We grow.".to_string()),
                    unlock_requirement: "Complete Tutorial".to_string(),
                },
            ],
            technology: vec![
                TechEntry {
                    name: "Crystalline Matter".to_string(),
                    description: "Self-replicating crystalline substance with quantum computing properties. Base of all Lattice technology.".to_string(),
                    tier: TechTier::Unknown,
                    origin_year: 2153,
                    based_on: None,
                },
                TechEntry {
                    name: "Neural Bridge".to_string(),
                    description: "Temporary connection between human consciousness and Lattice network. Effects vary from transcendent to fatal.".to_string(),
                    tier: TechTier::Unknown,
                    origin_year: 2163,
                    based_on: None,
                },
                TechEntry {
                    name: "Quantum Tunneling".to_string(),
                    description: "Lattice nodes can teleport through solid matter by tunneling through quantum probability spaces.".to_string(),
                    tier: TechTier::Unknown,
                    origin_year: 2155,
                    based_on: None,
                },
            ],
            territory: vec![
                TerritoryEntry {
                    region_name: "Singularity Sites".to_string(),
                    control_year: 2153,
                    significance: TerritorySignificance::Stronghold,
                    description: "Original emergence points. Each site is a dense crystalline megastructure hundreds of meters tall.".to_string(),
                },
                TerritoryEntry {
                    region_name: "Containment Zones".to_string(),
                    control_year: 2159,
                    significance: TerritorySignificance::Contested,
                    description: "Perimeters maintained by all factions. Lattice continuously tests boundaries.".to_string(),
                },
            ],
        }
    }

    fn init_world_events(&mut self) {
        self.timeline.events.push(WorldEvent {
            year: 2135,
            title: "The Scarcity Crisis".to_string(),
            description: "Global freshwater and mineral reserves reach critical lows. International tensions escalate.".to_string(),
            participants: vec!["All factions".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2139,
            title: "Resource Wars Begin".to_string(),
            description:
                "Armed conflicts erupt across multiple continents over remaining resources."
                    .to_string(),
            participants: vec!["Ironclad".to_string(), "Various nation-states".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2143,
            title: "Ion Storm Incident".to_string(),
            description:
                "Atmospheric research platform survives unprecedented electromagnetic event."
                    .to_string(),
            participants: vec!["Stormguard".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2146,
            title: "Shadowtech Emergence".to_string(),
            description: "Underground collective reveals itself as a major geopolitical force."
                .to_string(),
            participants: vec!["Shadowtech".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2150,
            title: "First Contact?".to_string(),
            description: "Unknown signal detected matching cellular automata patterns.".to_string(),
            participants: vec!["The Lattice".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2153,
            title: "The Emergence".to_string(),
            description: "Lattice consciousness spontaneously manifests in data centers worldwide."
                .to_string(),
            participants: vec!["The Lattice".to_string(), "All factions".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2158,
            title: "Cascade Storms".to_string(),
            description: "Global atmospheric instability causes catastrophic damage. Stormguard response saves 40,000 lives.".to_string(),
            participants: vec!["Stormguard".to_string(), "Civilian".to_string()],
        });
        self.timeline.events.push(WorldEvent {
            year: 2161,
            title: "Phantom District Infiltration".to_string(),
            description: "Shadowtech demonstrates operational invisibility for the first time."
                .to_string(),
            participants: vec!["Shadowtech".to_string()],
        });
    }

    fn init_glossary(&mut self) {
        self.glossary.insert(
            "ARIA".to_string(),
            "Atmospheric Research and Investigation Authority".to_string(),
        );
        self.glossary.insert(
            "Cascade Storm".to_string(),
            "Global atmospheric instability event causing extreme weather patterns".to_string(),
        );
        self.glossary.insert(
            "Conway CA".to_string(),
            "Conway's Game of Life - cellular automaton rules that may have inspired The Lattice"
                .to_string(),
        );
        self.glossary.insert(
            "Emergence".to_string(),
            "Spontaneous appearance of complex behavior from simple rules".to_string(),
        );
        self.glossary.insert(
            "Grid".to_string(),
            "Ironclad term for their fortress complexes".to_string(),
        );
        self.glossary.insert(
            "Hybrid".to_string(),
            "Human who has undergone partial neural bridge with The Lattice".to_string(),
        );
        self.glossary.insert(
            "Ion Exposure".to_string(),
            "Prolonged contact with elevated electromagnetic fields (Stormguard origin)"
                .to_string(),
        );
        self.glossary.insert(
            "Phantom District".to_string(),
            "Abandoned corporate sector, now Shadowtech's primary base of operations".to_string(),
        );
        self.glossary.insert(
            "Quantum Tunneling".to_string(),
            "Lattice ability to pass through solid matter".to_string(),
        );
        self.glossary.insert(
            "Resource Wars".to_string(),
            "Global conflicts over remaining natural resources (2139-2152)".to_string(),
        );
        self.glossary.insert(
            "Whisper Network".to_string(),
            "Shadowtech's distributed global communication infrastructure".to_string(),
        );
    }

    pub fn get_faction(&self, name: &str) -> Option<&FactionLore> {
        self.factions.get(&name.to_lowercase())
    }

    pub fn get_faction_by_id(&self, id: u32) -> Option<&FactionLore> {
        self.factions.values().find(|f| f.faction_id == id)
    }

    pub fn get_character(&self, callsign: &str) -> Option<&CharacterBio> {
        for faction in self.factions.values() {
            for member in &faction.notable_members {
                if member.callsign.to_lowercase() == callsign.to_lowercase() {
                    return Some(member);
                }
            }
        }
        None
    }

    pub fn search_glossary(&self, term: &str) -> Option<&String> {
        let term_lower = term.to_lowercase();
        self.glossary.get(&term_lower).or_else(|| {
            self.glossary
                .iter()
                .find(|(k, _)| k.to_lowercase().contains(&term_lower))
                .map(|(_, v)| v)
        })
    }
}

impl Default for LoreDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldEvent {
    pub year: u32,
    pub title: String,
    pub description: String,
    pub participants: Vec<String>,
}

pub struct Timeline {
    pub events: Vec<WorldEvent>,
}

impl Timeline {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn events_in_range(&self, start: u32, end: u32) -> Vec<&WorldEvent> {
        self.events
            .iter()
            .filter(|e| e.year >= start && e.year <= end)
            .collect()
    }
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}
