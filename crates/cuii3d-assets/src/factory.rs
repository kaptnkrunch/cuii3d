use cuii3d_common::asset_types::{AssetProvider, AssetProviderFactory};
use crate::asset_system::AssetSystem;

pub struct AssetSystemFactory;

impl AssetProviderFactory for AssetSystemFactory {
    fn create_provider(&self) -> Box<dyn AssetProvider> {
        Box::new(AssetSystem::new())
    }
}
