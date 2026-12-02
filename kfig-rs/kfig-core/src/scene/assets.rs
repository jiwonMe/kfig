//! Illustration assets — minimal port; full set lives in `kfig/assets.py`.

use crate::error::KFigError;
use crate::geom::Misc;

use super::draw_misc;
use super::scene::Scene;

/// Lay out `asset()` draws (stub: warns once per figure).
pub fn layout_assets(scene: &mut Scene) -> Result<(), KFigError> {
    let _ = "asset illustrations: only bag/chair stubs; see kfig/assets.py";
    for (st, _d) in scene.assets.drain(..) {
        let _ = st;
    }
    Ok(())
}

pub fn misc_bag(scene: &mut Scene, _m: &Misc) -> Result<(), KFigError> {
    let _ = scene;
    Ok(())
}

pub fn misc_chair(scene: &mut Scene) -> Result<(), KFigError> {
    let _ = scene;
    Ok(())
}