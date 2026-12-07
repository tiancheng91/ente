use anyhow::{Context, Result, ensure};
use ente_assets::AssetStore;
use ente_ml::{assets, indexing};
use std::path::Path;

pub(super) async fn run(image: String, offline: bool) -> Result<()> {
    ensure!(Path::new(&image).is_file(), "image file does not exist");
    let paths = initialize(offline).await?;
    let result = indexing::analyze_image(indexing::AnalyzeImageRequest {
        file_id: 0,
        source: indexing::ImageSource::Path(image),
        run_faces: true,
        run_clip: true,
        run_pets: false,
        generate_face_crops: false,
        model_paths: paths,
    });
    indexing::release_ml_runtime();
    let result = result?;
    let dimensions = result.clip.context("missing CLIP result")?.embedding.len();
    ensure!(dimensions > 0, "empty CLIP embedding");
    println!(
        "{}",
        serde_json::json!({
            "face_count": result.faces.context("missing face result")?.len(),
            "clip_dimensions": dimensions,
            "used_coreml": result.used_coreml,
        })
    );
    Ok(())
}

pub(super) async fn initialize(offline: bool) -> Result<ente_ml::ModelPaths> {
    let library = std::env::var_os("ENTE_ONNXRUNTIME_LIBRARY")
        .context("set ENTE_ONNXRUNTIME_LIBRARY to the ONNX Runtime library path")?;
    let _ = ort::init_from(Path::new(&library))
        .map_err(|error| anyhow::anyhow!("loading ONNX Runtime: {error}"))?;
    indexing::set_ml_execution_config(false);

    let cache = dirs::cache_dir()
        .context("cannot locate the model cache")?
        .join("ente/headless-ml");
    let store = AssetStore::new(&cache);
    let models = assets::indexing_assets(true, true, false);
    if offline {
        ensure!(
            models.iter().all(|m| store.is_downloaded(m)),
            "offline model cache is incomplete"
        );
    } else {
        store.download(&models, |_| {}, Default::default()).await?;
    }
    let paths = assets::indexing_model_paths(&store, true, true, false);
    indexing::init_ml_runtime(paths.clone());
    Ok(paths)
}
