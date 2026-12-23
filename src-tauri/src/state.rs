use std::path::PathBuf;

use limitloom_core::application::runtime::Runtime;

use crate::platform::panel::PanelState;
use crate::platform::surface::Surfaces;

pub struct AppState {
    pub runtime: Runtime,
    pub surfaces: Surfaces,
    pub panel: PanelState,
    pub app_data: PathBuf,
}
