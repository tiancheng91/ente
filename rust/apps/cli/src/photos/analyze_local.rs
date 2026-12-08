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
    eprintln!("Preparing ML runtime and checking cached models...");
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
        let mut reported = vec![None; models.len()];
        store
            .download(
                &models,
                |event| {
                    if event.queued {
                        return;
                    }
                    let now = std::time::Instant::now();
                    let last = &mut reported[event.asset_index];
                    let progress = event.asset_progress;
                    if !progress.file_complete
                        && last.is_some_and(|time| now.duration_since(time).as_secs() < 2)
                    {
                        return;
                    }
                    *last = Some(now);
                    let mib = progress.downloaded_bytes as f64 / 1048576.0;
                    match progress.total_bytes {
                        Some(total) if total > 0 => eprintln!(
                            "Model {}/{} {}: {:.1}/{:.1} MiB ({:.0}%)",
                            event.asset_index + 1,
                            models.len(),
                            progress.label,
                            mib,
                            total as f64 / 1048576.0,
                            100.0 * progress.downloaded_bytes as f64 / total as f64
                        ),
                        _ => eprintln!(
                            "Model {}/{} {}: {:.1} MiB",
                            event.asset_index + 1,
                            models.len(),
                            progress.label,
                            mib
                        ),
                    }
                },
                Default::default(),
            )
            .await?;
    }
    eprintln!("Models ready.");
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
    #[cfg(all(feature = "embedded-ort", unix))]
    {
        let directory = tempfile::tempdir().context("creating private ONNX Runtime directory")?;
        let path = directory.path().join(format!(
            "{}onnxruntime{}",
            std::env::consts::DLL_PREFIX,
            std::env::consts::DLL_SUFFIX
        ));
        std::fs::write(
            &path,
            include_bytes!(env!("ENTE_BUILD_ONNXRUNTIME_LIBRARY")),
        )
        .context("unpacking embedded ONNX Runtime")?;
        // init_from loads the dylib synchronously and retains its handle.
        load(&path)
    }
    #[cfg(all(feature = "embedded-ort", windows))]
    {
        // Windows keeps loaded DLLs locked. Reuse an immutable per-build copy.
        use sha2::{Digest, Sha256};
        use std::io::Write;
        let bytes = include_bytes!(env!("ENTE_BUILD_ONNXRUNTIME_LIBRARY"));
        let directory = dirs::cache_dir()
            .context("cannot locate runtime cache")?
            .join("ente/headless-ml/runtime")
            .join(format!("{:x}", Sha256::digest(bytes)));
        std::fs::create_dir_all(&directory)?;
        let path = directory.join("onnxruntime.dll");
        if !path.try_exists()? {
            let mut tmp = tempfile::NamedTempFile::new_in(directory)?;
            tmp.write_all(bytes)?;
            if let Err(e) = tmp.persist_noclobber(&path) {
                if e.error.kind() != std::io::ErrorKind::AlreadyExists {
                    return Err(e.into());
                }
            }
        }
        ensure!(
            std::fs::read(&path)?.as_slice() == bytes,
            "cached ONNX Runtime differs from embedded DLL"
        );
        load(&path)
    }
    #[cfg(not(feature = "embedded-ort"))]
    anyhow::bail!("set ENTE_ONNXRUNTIME_LIBRARY to the ONNX Runtime library path")
}
