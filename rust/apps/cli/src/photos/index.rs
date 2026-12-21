use super::{analyze_local, replica::Replica};
use anyhow::{Context, Result, bail};
use ente_core::Session;
use ente_ml::indexing::{self, AnalyzeImageRequest, ImageSource};
use ente_photos::{
    files::{self, File, Kind},
    ml_commit::{self, Indexed, IndexedFace, Upload},
    ml_data::{self, Hydrated, Wanted},
};

pub(super) fn eligible_ids(
    replica: &Replica<'_>,
    album: Option<i64>,
    user_id: i64,
) -> Result<Vec<i64>> {
    replica.files(album, None, None, |rows| {
        let mut ids = Vec::new();
        for entry in rows {
            let entry = entry?;
            if entry.owner_id == user_id && entry.file?.kind == Kind::Image {
                ids.push(entry.id);
            }
        }
        Ok(ids)
    })
}

pub(super) async fn run(
    album: Option<i64>,
    limit: Option<usize>,
    dry_run: bool,
    rescan: bool,
    cache: &mut super::ml::Cache,
    session: &Session,
    replica: &Replica<'_>,
) -> Result<()> {
    let ids = eligible_ids(replica, album, session.user_id)?;
    let mut processed = 0usize;
    let mut skipped = 0usize;
    let verified = cache.verified()?;
    let failed = cache.failed()?;
    let mut failed_ids = Vec::new();
    let mut cached = 0usize;
    let mut paths = None;
    let total = ids.len();
    let (reusable, blocked) = if rescan {
        (0, 0)
    } else {
        (
            ids.iter().filter(|id| verified.contains(id)).count(),
            ids.iter().filter(|id| failed.contains(id)).count(),
        )
    };
    eprintln!(
        "{total} eligible images: {reusable} previously verified, {blocked} unsupported, {} to check remotely.",
        total - reusable - blocked
    );
    let mut last_report = std::time::Instant::now();
    for (offset, id) in ids.into_iter().enumerate() {
        if limit.is_some_and(|limit| processed >= limit) {
            break;
        }
        if last_report.elapsed().as_secs() >= 5 {
            eprintln!(
                "Checking image {}/{total} ({} processed, {skipped} skipped)",
                offset + 1,
                processed
            );
            last_report = std::time::Instant::now();
        }
        if failed.contains(&id) && !rescan {
            skipped += 1;
            cached += 1;
            continue;
        }
        if verified.contains(&id) {
            if !rescan {
                skipped += 1;
                cached += 1;
                continue;
            }
            cache.invalidate(id)?;
        }
        let file = replica.files_with_ids(album, &[id].into(), |rows| {
            rows.next().context("file disappeared from replica")??.file
        })?;
        let wanted = Wanted {
            file_id: id,
            key: Some(&file.key),
            faces: true,
            clip: true,
        };
        let mut remote = ml_data::hydrate(session, cache.store(), &[wanted]).await?;
        let (_, outcome) = remote.pop().context("missing index lookup result")?;
        let (faces, clip, existing) = match outcome {
            Hydrated::Absent => (true, true, None),
            Hydrated::Found {
                stored_faces,
                stored_clip,
                json,
            } => (!stored_faces, !stored_clip, json),
            Hydrated::Unreadable(e) => {
                return Err(e).context(format!("cannot read index for {id}"));
            }
            Hydrated::Unavailable => bail!("remote index unavailable for {id}"),
        };
        if !faces && !clip {
            cache.verify(id, None)?;
            skipped += 1;
            continue;
        }
        if !dry_run {
            if paths.is_none() {
                paths = Some(analyze_local::initialize(false).await?);
            }
            let indexed = match analyze(
                session,
                &file,
                faces,
                clip,
                paths.as_ref().context("missing model paths")?,
            )
            .await
            {
                Ok(indexed) => indexed,
                Err(err) => {
                    let Some(ente_ml::error::MlError::Decode(reason)) =
                        err.downcast_ref::<ente_ml::error::MlError>()
                    else {
                        return Err(err);
                    };
                    let permanent = failed.contains(&id) || unsupported(reason);
                    if permanent {
                        cache.mark_failed(id)?;
                    }
                    let retry = if permanent {
                        "retry with --rescan"
                    } else {
                        "retry next scan"
                    };
                    eprintln!("Image {id}: {err} ({retry})");
                    failed_ids.push(id);
                    continue;
                }
            };
            anyhow::ensure!(
                (!faces || indexed.faces.is_some()) && (!clip || indexed.clip.is_some()),
                "incomplete inference for image {id}"
            );
            let started = chrono::Utc::now().timestamp_micros();
            eprintln!("Image {id}: uploading encrypted index...");
            ml_commit::commit(
                session,
                cache.store(),
                &indexed,
                &Upload {
                    key: &file.key,
                    existing: existing.as_deref(),
                    client: "ente-headless-ml",
                    flags: 0,
                },
            )
            .await?;
            cache.verify(id, Some((started, chrono::Utc::now().timestamp_micros())))?;
        }
        processed += 1;
        if !dry_run {
            eprintln!(
                "Indexed {processed} (image {id}, scanned {}/{total})",
                offset + 1
            );
        }
    }
    indexing::release_ml_runtime();
    println!(
        "{}",
        serde_json::json!({"dry_run":dry_run, "pending":if dry_run {processed} else {0}, "indexed":if dry_run {0} else {processed}, "skipped":skipped, "cached":cached, "failed_ids":failed_ids})
    );
    Ok(())
}

// The image backend flattens codec-specific errors into a string.
fn unsupported(reason: &str) -> bool {
    let message = reason.to_ascii_lowercase();
    message.contains("unsupported:")
        || message.contains("not supported")
        || message.contains("image format could not be determined")
}

async fn analyze(
    session: &Session,
    file: &File,
    faces: bool,
    clip: bool,
    paths: &ente_ml::ModelPaths,
) -> Result<Indexed> {
    eprintln!("Image {}: downloading and decrypting original...", file.id);
    let original = files::download(
        session,
        file.id,
        &file.key,
        &file.header,
        tempfile::NamedTempFile::new,
    )
    .await?;
    eprintln!(
        "Image {}: running inference (Face={faces}, CLIP={clip})...",
        file.id
    );
    let result = indexing::analyze_image(AnalyzeImageRequest {
        file_id: file.id,
        source: ImageSource::Path(
            original
                .path()
                .to_str()
                .context("invalid temporary path")?
                .to_owned(),
        ),
        run_faces: faces,
        run_clip: clip,
        run_pets: false,
        generate_face_crops: false,
        model_paths: paths.clone(),
    })?;
    Ok(Indexed {
        file_id: file.id,
        width: result.decoded_image_size.width.into(),
        height: result.decoded_image_size.height.into(),
        faces: result.faces.map(|rows| {
            rows.into_iter()
                .map(|face| IndexedFace {
                    face_id: face.face_id,
                    box_xyxy: face.detection.box_xyxy,
                    landmarks: face.detection.keypoints.to_vec(),
                    score: face.detection.score,
                    blur: face.blur_value,
                    embedding: face.embedding,
                })
                .collect()
        }),
        clip: result.clip.map(|c| c.embedding),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn unsupported_hevc_is_persistent_but_io_errors_are_not() {
        assert!(super::unsupported(
            "pure-Rust HEVC backend failed to decode frame: unsupported: IPCM (pcm_enabled_flag)"
        ));
        assert!(!super::unsupported("failed to open image file"));
    }
}
