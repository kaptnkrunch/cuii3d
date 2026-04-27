use cuii3d_ecs::Handle;
use cuii3d_common::asset_types::{Texture, Mesh};
use std::marker::PhantomData;

pub fn create_handle<T>() -> Handle<T> {
    Handle {
        id: 0,
        _phantom: PhantomData,
    }
}

pub fn default_handle<T>() -> Handle<T> {
    create_handle()
}

pub fn default_mesh() -> Mesh {
    Mesh { id: 0 }
}
