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
    load_runtime()?;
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

fn load_runtime() -> Result<()> {
    fn load(path: &Path) -> Result<()> {
        ort::init_from(path).map_err(|e| anyhow::anyhow!("loading ONNX Runtime: {e}"))?;
        Ok(())
    }

    if let Some(path) = std::env::var_os("ENTE_ONNXRUNTIME_LIBRARY") {
        return load(Path::new(&path));
    }
    #[cfg(all(feature = "embedded-ort", target_os = "macos", target_arch = "aarch64"))]
    {
        let directory = tempfile::tempdir().context("creating private ONNX Runtime directory")?;
        let path = directory.path().join("libonnxruntime.dylib");
        std::fs::write(
            &path,
            include_bytes!(env!("ENTE_BUILD_ONNXRUNTIME_LIBRARY")),
        )
        .context("unpacking embedded ONNX Runtime")?;
        // init_from loads the dylib synchronously and retains its handle.
        load(&path)
    }
    #[cfg(not(all(feature = "embedded-ort", target_os = "macos", target_arch = "aarch64")))]
    anyhow::bail!("set ENTE_ONNXRUNTIME_LIBRARY to the ONNX Runtime library path")
}
