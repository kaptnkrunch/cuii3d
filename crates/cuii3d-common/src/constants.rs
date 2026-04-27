//! Shared constants

/// Maximum number of players
pub const MAX_PLAYERS: u32 = 27648;

/// Minimum tick rate (for 256 players)
pub const MIN_TICK_RATE: u32 = 30;

/// Maximum tick rate (for 4 players)
pub const MAX_TICK_RATE: u32 = 120;

/// Default tick rate
pub const DEFAULT_TICK_RATE: u32 = 60;

/// Maximum message size in bytes
pub const MAX_MESSAGE_SIZE: u32 = 64 * 1024; // 64KB

/// Heartbeat interval in milliseconds
pub const HEARTBEAT_INTERVAL_MS: u64 = 1000;

/// Connection timeout in milliseconds
pub const CONNECTION_TIMEOUT_MS: u64 = 10000;

/// Snapshot buffer size (number of snapshots to keep)
pub const SNAPSHOT_BUFFER_SIZE: usize = 64;

/// Interpolation buffer size
pub const INTERP_BUFFER_SIZE: usize = 32;

/// Maximum interpolation delay in seconds
pub const MAX_INTERP_DELAY: f64 = 0.1;

/// Player name max length
pub const MAX_PLAYER_NAME_LEN: usize = 32;

/// Protocol version
pub const PROTOCOL_VERSION: u32 = 1;
