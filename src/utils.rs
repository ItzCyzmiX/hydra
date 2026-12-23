use itertools::Itertools;

use crate::{EngineResult, engine::EngineError, ffi::sdl::SDL_GetError};
use std::{ffi::CStr, path::Path};

pub(crate) fn sdl_error() -> String {
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}

pub(crate) fn validate_asset(
    path: &str,
    suported_file_types: Vec<&'static str>,
) -> EngineResult<()> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(EngineError::AssetLoad {
            path: path.into(),
            message: "It doesnt exist".into(),
        });
    }
    if !p.is_file()
        || !p
            .extension()
            .is_some_and(|ext| suported_file_types.contains(&ext.to_str().unwrap()))
    {
        return Err(EngineError::AssetLoad {
            path: path.into(),
            message: format!(
                "Its of invalid format (expected one of {})",
                suported_file_types.iter().format(", ")
            )
            .into(),
        });
    }
    Ok(())
}
